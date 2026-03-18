use std::collections::{BTreeMap, HashMap, HashSet};

use proc_macro::TokenStream;
use proc_macro2::{Span, TokenStream as TokenStream2};
use quote::{format_ident, quote};
use syn::parse::{Parse, ParseStream};
use syn::punctuated::Punctuated;
use syn::spanned::Spanned;
use syn::{
    parse_macro_input, AngleBracketedGenericArguments, BinOp, Expr, ExprBinary, ExprCall, ExprCast,
    ExprLit, ExprParen, ExprPath, ExprUnary, FnArg, GenericArgument, Ident, ItemFn, Lit, LitInt,
    Local, Pat, PatIdent, PatTuple, Path, PathArguments, ReturnType, Stmt, Token, Type, TypePath,
    UnOp, Visibility,
};

mod codegen;
mod infer;
mod parse;
mod util;

use codegen::generate_module;
use infer::analyze_liveness_and_domains;
use infer::infer_types_and_domains;
use parse::parse_module_spec;

#[proc_macro_attribute]
pub fn module(attr: TokenStream, item: TokenStream) -> TokenStream {
    let args = parse_macro_input!(attr as ModuleAttr);
    let input = parse_macro_input!(item as ItemFn);

    match expand_module(args, input) {
        Ok(tokens) => tokens.into(),
        Err(err) => err.to_compile_error().into(),
    }
}

#[derive(Default)]
struct ModuleAttr {
    name: Option<String>,
}

impl Parse for ModuleAttr {
    fn parse(input: ParseStream<'_>) -> syn::Result<Self> {
        if input.is_empty() {
            return Ok(Self::default());
        }

        let ident: Ident = input.parse()?;
        if ident != "name" {
            return Err(syn::Error::new(ident.span(), "expected `name = \"...\"`"));
        }
        input.parse::<Token![=]>()?;
        let value: syn::LitStr = input.parse()?;
        if !input.is_empty() {
            return Err(input.error("unexpected extra attribute arguments"));
        }
        Ok(Self {
            name: Some(value.value()),
        })
    }
}

#[derive(Clone)]
struct StreamParam {
    name: Ident,
    value_ty: Type,
    domain_ty: Type,
    domain_key: String,
}

#[derive(Clone)]
struct ScalarParam {
    name: Ident,
    ty: Type,
}

#[derive(Clone)]
enum Param {
    Stream(StreamParam),
    Scalar(ScalarParam),
}

#[derive(Clone)]
enum SymbolKind {
    StreamParam(StreamParam),
    ScalarParam(ScalarParam),
    BindingOutput {
        binding_idx: usize,
        output_idx: usize,
    },
}

#[derive(Clone)]
struct Symbol {
    kind: SymbolKind,
}

#[derive(Clone)]
struct Binding {
    outputs: Vec<Ident>,
    expr: ExprNode,
    span: Span,
}

#[derive(Clone)]
enum ReturnExpr {
    Single(ExprNode),
    Tuple(Vec<ExprNode>),
}

#[derive(Clone)]
enum ExprNode {
    Ref(Ident),
    Literal(Lit),
    Paren(Box<ExprNode>),
    Neg {
        expr: Box<ExprNode>,
        span: Span,
    },
    Not {
        expr: Box<ExprNode>,
        span: Span,
    },
    Cast {
        expr: Box<ExprNode>,
        ty: Type,
        span: Span,
    },
    Binary {
        op: BinOpKind,
        lhs: Box<ExprNode>,
        rhs: Box<ExprNode>,
        span: Span,
    },
    Call(CallNode),
}

#[derive(Clone, Copy)]
enum BinOpKind {
    Add,
    Sub,
    Mul,
    Div,
    Lt,
    Le,
    Gt,
    Ge,
    Eq,
    Ne,
    And,
    Or,
}

#[derive(Clone)]
struct CallNode {
    id: usize,
    kind: CallKind,
    args: Vec<ExprNode>,
    span: Span,
}

#[derive(Clone)]
enum CallKind {
    Lag { depth: LitInt },
    Returns { depth: LitInt },
    Hold { to_domain: Type, to_key: String },
    WindowSum { to_domain: Type, to_key: String },
    Rolling { op: RollingKind, depth: LitInt },
    PairRolling { op: PairRollingKind, depth: LitInt },
    Cumulative { op: CumulativeKind },
    Select,
    UnaryMath { op: UnaryMathKind },
    BinaryMath { op: BinaryMathKind },
    Module,
}

#[derive(Clone, Copy)]
enum RollingKind {
    Sum,
    Mean,
    Std,
    Min,
    Max,
    Product,
    Rank,
    ArgMax,
    ArgMin,
    Ema,
    DecayLinear,
}

#[derive(Clone, Copy)]
enum PairRollingKind {
    Corr,
    Cov,
}

#[derive(Clone, Copy)]
enum CumulativeKind {
    Sum,
    Product,
    Min,
    Max,
}

#[derive(Clone, Copy)]
enum UnaryMathKind {
    Abs,
    Log,
    Sign,
    Sqrt,
    Floor,
    Ceil,
}

#[derive(Clone, Copy)]
enum BinaryMathKind {
    Pow,
    Min,
    Max,
}

#[derive(Clone)]
struct OutputSlot {
    domain_key: Option<String>,
    type_key: Option<String>,
    live: bool,
}

#[derive(Clone)]
struct Analysis {
    bindings: Vec<BindingAnalysis>,
    live_stream_inputs: HashSet<String>,
    relevant_domains: Vec<String>,
}

#[derive(Clone)]
struct BindingAnalysis {
    outputs: Vec<OutputSlot>,
    active_domains: HashSet<String>,
    live: bool,
}

struct ModuleSpec {
    vis: Visibility,
    fn_name: Ident,
    struct_name: Ident,
    params: Vec<Param>,
    bindings: Vec<Binding>,
    returns: ReturnExpr,
    return_types: Vec<(Type, String)>,
    symbols: HashMap<String, Symbol>,
    binding_slots: Vec<Vec<OutputSlot>>,
    domains: BTreeMap<String, Type>,
    types: BTreeMap<String, Type>,
    calls: BTreeMap<usize, CallInfo>,
}

#[derive(Clone)]
struct CallInfo {
    field_ident: Ident,
    kind: CallKind,
    callee_path: Path,
    output_domains: Vec<Option<String>>,
    output_types: Vec<Option<String>>,
    stream_args: Vec<usize>,
    scalar_args: Vec<usize>,
    stream_arg_summaries: Vec<CachedExprSummary>,
}

#[derive(Clone, Default)]
struct CachedExprSummary {
    domain_key: Option<String>,
    type_key: Option<String>,
}

trait ExprSpan {
    fn span(&self) -> Span;
}

impl ExprSpan for ExprNode {
    fn span(&self) -> Span {
        match self {
            ExprNode::Ref(ident) => ident.span(),
            ExprNode::Literal(lit) => lit.span(),
            ExprNode::Paren(inner) => inner.span(),
            ExprNode::Neg { span, .. } => *span,
            ExprNode::Not { span, .. } => *span,
            ExprNode::Cast { span, .. } => *span,
            ExprNode::Binary { span, .. } => *span,
            ExprNode::Call(call) => call.span,
        }
    }
}

fn expand_module(args: ModuleAttr, item: ItemFn) -> syn::Result<TokenStream2> {
    let mut spec = parse_module_spec(args, item)?;
    infer_types_and_domains(&mut spec)?;
    let analysis = analyze_liveness_and_domains(&spec)?;
    generate_module(&spec, &analysis)
}
