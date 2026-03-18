use super::*;

pub(super) fn parse_module_spec(args: ModuleAttr, item: ItemFn) -> syn::Result<ModuleSpec> {
    if !item.sig.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(
            &item.sig.generics,
            "generic parameters are not supported in v0.1 modules",
        ));
    }
    if item.sig.constness.is_some()
        || item.sig.asyncness.is_some()
        || item.sig.unsafety.is_some()
        || item.sig.abi.is_some()
    {
        return Err(syn::Error::new_spanned(
            &item.sig,
            "unsupported function modifiers on #[module]",
        ));
    }

    let struct_name = if let Some(name) = args.name {
        Ident::new(&name, item.sig.ident.span())
    } else {
        Ident::new(
            &util::pascal_case(&item.sig.ident.to_string()),
            item.sig.ident.span(),
        )
    };

    let mut domains = BTreeMap::new();
    let mut types = BTreeMap::new();
    let mut params = Vec::new();
    let mut symbols = HashMap::new();

    for arg in &item.sig.inputs {
        let FnArg::Typed(typed) = arg else {
            return Err(syn::Error::new_spanned(
                arg,
                "receiver parameters are not supported",
            ));
        };
        let pat = match typed.pat.as_ref() {
            Pat::Ident(PatIdent { ident, .. }) => ident.clone(),
            _ => {
                return Err(syn::Error::new_spanned(
                    &typed.pat,
                    "module parameters must be simple identifiers",
                ));
            }
        };
        if let Some((value_ty, domain_ty)) = util::parse_stream_type(&typed.ty)? {
            let domain_key = util::type_key(&domain_ty);
            domains
                .entry(domain_key.clone())
                .or_insert((*domain_ty).clone());
            types
                .entry(util::type_key(&value_ty))
                .or_insert((*value_ty).clone());
            let param = StreamParam {
                name: pat.clone(),
                value_ty: (*value_ty).clone(),
                domain_ty: (*domain_ty).clone(),
                domain_key: domain_key.clone(),
            };
            symbols.insert(
                pat.to_string(),
                Symbol {
                    kind: SymbolKind::StreamParam(param.clone()),
                },
            );
            params.push(Param::Stream(param));
        } else {
            let scalar = ScalarParam {
                name: pat.clone(),
                ty: (*typed.ty).clone(),
            };
            types
                .entry(util::type_key(&scalar.ty))
                .or_insert(scalar.ty.clone());
            symbols.insert(
                pat.to_string(),
                Symbol {
                    kind: SymbolKind::ScalarParam(scalar.clone()),
                },
            );
            params.push(Param::Scalar(scalar));
        }
    }

    let return_types = parse_return_types(&item.sig.output, &mut domains, &mut types)?;

    let mut calls = BTreeMap::new();
    let mut call_counters = HashMap::<String, usize>::new();
    let mut next_call_id = 0usize;
    let mut bindings = Vec::new();
    let mut binding_slots = Vec::new();

    let mut stmts = item.block.stmts.iter().peekable();
    while let Some(stmt) = stmts.next() {
        match stmt {
            Stmt::Local(local) => {
                let binding = parse_local_binding(
                    local,
                    &mut next_call_id,
                    &mut calls,
                    &mut call_counters,
                    &item.sig.ident,
                    &symbols,
                )?;
                let binding_idx = bindings.len();
                for (output_idx, ident) in binding.outputs.iter().enumerate() {
                    symbols.insert(
                        ident.to_string(),
                        Symbol {
                            kind: SymbolKind::BindingOutput {
                                binding_idx,
                                output_idx,
                            },
                        },
                    );
                }
                binding_slots.push(
                    binding
                        .outputs
                        .iter()
                        .map(|_| OutputSlot {
                            domain_key: None,
                            type_key: None,
                            live: false,
                        })
                        .collect(),
                );
                bindings.push(binding);
                if stmts.peek().is_none() {
                    return Err(syn::Error::new(
                        stmt.span(),
                        "module body must end with a tail expression",
                    ));
                }
            }
            Stmt::Expr(expr, None) => {
                if stmts.peek().is_some() {
                    return Err(syn::Error::new(
                        expr.span(),
                        "only let bindings may appear before the tail expression",
                    ));
                }
                let returns = parse_return_expr(
                    expr,
                    return_types.len(),
                    &mut next_call_id,
                    &mut calls,
                    &mut call_counters,
                    &item.sig.ident,
                    &symbols,
                )?;
                let returns = normalize_return_exprs(
                    returns,
                    &mut bindings,
                    &mut binding_slots,
                    &mut symbols,
                );
                return Ok(ModuleSpec {
                    vis: item.vis,
                    fn_name: item.sig.ident,
                    struct_name,
                    params,
                    bindings,
                    returns,
                    return_types,
                    symbols,
                    binding_slots,
                    domains,
                    types,
                    calls,
                });
            }
            Stmt::Expr(_, Some(_)) => {
                return Err(syn::Error::new(
                    stmt.span(),
                    "return statements are not supported",
                ));
            }
            Stmt::Item(item) => {
                return Err(syn::Error::new_spanned(
                    item,
                    "items inside #[module] are not supported",
                ));
            }
            Stmt::Macro(_) => {
                return Err(syn::Error::new(
                    stmt.span(),
                    "macros inside #[module] are not supported",
                ));
            }
        }
    }

    Err(syn::Error::new(
        item.sig.ident.span(),
        "module body must end with a tail expression",
    ))
}

fn normalize_return_exprs(
    returns: ReturnExpr,
    bindings: &mut Vec<Binding>,
    binding_slots: &mut Vec<Vec<OutputSlot>>,
    symbols: &mut HashMap<String, Symbol>,
) -> ReturnExpr {
    match returns {
        ReturnExpr::Single(expr) => {
            let (binding_expr, ret_expr) = normalize_return_leaf(expr, bindings.len());
            if let Some(binding) = binding_expr {
                let binding_idx = bindings.len();
                let ident = binding.outputs[0].clone();
                symbols.insert(
                    ident.to_string(),
                    Symbol {
                        kind: SymbolKind::BindingOutput {
                            binding_idx,
                            output_idx: 0,
                        },
                    },
                );
                binding_slots.push(vec![OutputSlot {
                    domain_key: None,
                    type_key: None,
                    live: false,
                }]);
                bindings.push(binding);
            }
            ReturnExpr::Single(ret_expr)
        }
        ReturnExpr::Tuple(exprs) => {
            let mut out = Vec::new();
            for expr in exprs {
                let (binding_expr, ret_expr) = normalize_return_leaf(expr, bindings.len());
                if let Some(binding) = binding_expr {
                    let binding_idx = bindings.len();
                    let ident = binding.outputs[0].clone();
                    symbols.insert(
                        ident.to_string(),
                        Symbol {
                            kind: SymbolKind::BindingOutput {
                                binding_idx,
                                output_idx: 0,
                            },
                        },
                    );
                    binding_slots.push(vec![OutputSlot {
                        domain_key: None,
                        type_key: None,
                        live: false,
                    }]);
                    bindings.push(binding);
                }
                out.push(ret_expr);
            }
            ReturnExpr::Tuple(out)
        }
    }
}

fn normalize_return_leaf(expr: ExprNode, index: usize) -> (Option<Binding>, ExprNode) {
    if matches!(expr, ExprNode::Ref(_)) {
        (None, expr)
    } else {
        let ident = format_ident!("__ret_{}", index);
        (
            Some(Binding {
                outputs: vec![ident.clone()],
                expr,
                span: ident.span(),
            }),
            ExprNode::Ref(ident),
        )
    }
}

fn parse_return_types(
    output: &ReturnType,
    domains: &mut BTreeMap<String, Type>,
    types: &mut BTreeMap<String, Type>,
) -> syn::Result<Vec<(Type, String)>> {
    let ReturnType::Type(_, ty) = output else {
        return Err(syn::Error::new(
            output.span(),
            "#[module] requires an explicit Stream return type",
        ));
    };

    match ty.as_ref() {
        Type::Tuple(tuple) => {
            if tuple.elems.is_empty() {
                return Err(syn::Error::new_spanned(
                    ty,
                    "unit returns are not supported",
                ));
            }
            let mut out = Vec::new();
            for elem in &tuple.elems {
                let Some((value_ty, domain_ty)) = util::parse_stream_type(elem)? else {
                    return Err(syn::Error::new_spanned(
                        elem,
                        "return values must be Stream<T, D>",
                    ));
                };
                let domain_key = util::type_key(&domain_ty);
                domains
                    .entry(domain_key.clone())
                    .or_insert((*domain_ty).clone());
                types
                    .entry(util::type_key(&value_ty))
                    .or_insert((*value_ty).clone());
                out.push(((*value_ty).clone(), domain_key));
            }
            Ok(out)
        }
        _ => {
            let Some((value_ty, domain_ty)) = util::parse_stream_type(ty)? else {
                return Err(syn::Error::new_spanned(
                    ty,
                    "return value must be Stream<T, D>",
                ));
            };
            let domain_key = util::type_key(&domain_ty);
            domains
                .entry(domain_key.clone())
                .or_insert((*domain_ty).clone());
            types
                .entry(util::type_key(&value_ty))
                .or_insert((*value_ty).clone());
            Ok(vec![((*(value_ty)).clone(), domain_key)])
        }
    }
}

fn parse_local_binding(
    local: &Local,
    next_call_id: &mut usize,
    calls: &mut BTreeMap<usize, CallInfo>,
    call_counters: &mut HashMap<String, usize>,
    current_fn: &Ident,
    symbols: &HashMap<String, Symbol>,
) -> syn::Result<Binding> {
    let init = local
        .init
        .as_ref()
        .ok_or_else(|| syn::Error::new(local.span(), "let bindings must have an initializer"))?;
    let (outputs, expected_arity) = parse_binding_pattern(&local.pat)?;
    let expr = parse_expr_node(
        &init.expr,
        expected_arity,
        next_call_id,
        calls,
        call_counters,
        current_fn,
        symbols,
    )?;
    Ok(Binding {
        outputs,
        expr,
        span: local.span(),
    })
}

fn parse_return_expr(
    expr: &Expr,
    return_arity: usize,
    next_call_id: &mut usize,
    calls: &mut BTreeMap<usize, CallInfo>,
    call_counters: &mut HashMap<String, usize>,
    current_fn: &Ident,
    symbols: &HashMap<String, Symbol>,
) -> syn::Result<ReturnExpr> {
    match expr {
        Expr::Tuple(tuple) => {
            if return_arity != tuple.elems.len() {
                return Err(syn::Error::new_spanned(
                    tuple,
                    "return tuple arity does not match the declared return type",
                ));
            }
            let mut elems = Vec::new();
            for elem in &tuple.elems {
                elems.push(parse_expr_node(
                    elem,
                    1,
                    next_call_id,
                    calls,
                    call_counters,
                    current_fn,
                    symbols,
                )?);
            }
            Ok(ReturnExpr::Tuple(elems))
        }
        _ => {
            if return_arity != 1 {
                return Err(syn::Error::new_spanned(
                    expr,
                    "return shape does not match the declared return type",
                ));
            }
            Ok(ReturnExpr::Single(parse_expr_node(
                expr,
                1,
                next_call_id,
                calls,
                call_counters,
                current_fn,
                symbols,
            )?))
        }
    }
}

fn parse_binding_pattern(pat: &Pat) -> syn::Result<(Vec<Ident>, usize)> {
    match pat {
        Pat::Ident(PatIdent { ident, .. }) => Ok((vec![ident.clone()], 1)),
        Pat::Tuple(PatTuple { elems, .. }) => {
            if elems.is_empty() {
                return Err(syn::Error::new_spanned(
                    pat,
                    "empty tuple patterns are not supported",
                ));
            }
            let mut out = Vec::new();
            for elem in elems {
                match elem {
                    Pat::Ident(PatIdent { ident, .. }) => out.push(ident.clone()),
                    _ => {
                        return Err(syn::Error::new_spanned(
                            elem,
                            "only flat identifier tuple destructuring is supported",
                        ))
                    }
                }
            }
            Ok((out.clone(), out.len()))
        }
        _ => Err(syn::Error::new_spanned(
            pat,
            "only simple identifier bindings or flat tuple destructuring are supported",
        )),
    }
}

fn parse_expr_node(
    expr: &Expr,
    expected_arity: usize,
    next_call_id: &mut usize,
    calls: &mut BTreeMap<usize, CallInfo>,
    call_counters: &mut HashMap<String, usize>,
    current_fn: &Ident,
    symbols: &HashMap<String, Symbol>,
) -> syn::Result<ExprNode> {
    match expr {
        Expr::Path(path) => parse_ref_expr(path, expected_arity, symbols),
        Expr::Lit(ExprLit { lit, .. }) => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(
                    expr,
                    "a scalar literal cannot satisfy a multi-output binding",
                ));
            }
            Ok(ExprNode::Literal(lit.clone()))
        }
        Expr::Paren(ExprParen { expr, .. }) => Ok(ExprNode::Paren(Box::new(parse_expr_node(
            expr,
            expected_arity,
            next_call_id,
            calls,
            call_counters,
            current_fn,
            symbols,
        )?))),
        Expr::Binary(ExprBinary {
            left, op, right, ..
        }) => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(
                    expr,
                    "binary expressions produce one output",
                ));
            }
            let op = match op {
                BinOp::Add(_) => BinOpKind::Add,
                BinOp::Sub(_) => BinOpKind::Sub,
                BinOp::Mul(_) => BinOpKind::Mul,
                BinOp::Div(_) => BinOpKind::Div,
                BinOp::Lt(_) => BinOpKind::Lt,
                BinOp::Le(_) => BinOpKind::Le,
                BinOp::Gt(_) => BinOpKind::Gt,
                BinOp::Ge(_) => BinOpKind::Ge,
                BinOp::Eq(_) => BinOpKind::Eq,
                BinOp::Ne(_) => BinOpKind::Ne,
                BinOp::BitAnd(_) => BinOpKind::And,
                BinOp::BitOr(_) => BinOpKind::Or,
                _ => {
                    return Err(syn::Error::new_spanned(
                        op,
                        "unsupported binary operator in #[module]",
                    ))
                }
            };
            Ok(ExprNode::Binary {
                op,
                lhs: Box::new(parse_expr_node(
                    left,
                    1,
                    next_call_id,
                    calls,
                    call_counters,
                    current_fn,
                    symbols,
                )?),
                rhs: Box::new(parse_expr_node(
                    right,
                    1,
                    next_call_id,
                    calls,
                    call_counters,
                    current_fn,
                    symbols,
                )?),
                span: expr.span(),
            })
        }
        Expr::Cast(ExprCast {
            expr: inner, ty, ..
        }) => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(expr, "casts produce one output"));
            }
            Ok(ExprNode::Cast {
                expr: Box::new(parse_expr_node(
                    inner,
                    1,
                    next_call_id,
                    calls,
                    call_counters,
                    current_fn,
                    symbols,
                )?),
                ty: (**ty).clone(),
                span: expr.span(),
            })
        }
        Expr::Call(call) => parse_call_expr(
            call,
            expected_arity,
            next_call_id,
            calls,
            call_counters,
            current_fn,
            symbols,
        ),
        Expr::MethodCall(_) => Err(syn::Error::new_spanned(
            expr,
            "method calls are not supported in v0.1",
        )),
        Expr::Closure(_) => Err(syn::Error::new_spanned(
            expr,
            "closures are not supported in v0.1",
        )),
        Expr::Unary(ExprUnary {
            op, expr: inner, ..
        }) => match op {
            UnOp::Neg(_) => {
                if expected_arity != 1 {
                    return Err(syn::Error::new_spanned(
                        expr,
                        "unary negation produces one output",
                    ));
                }
                Ok(ExprNode::Neg {
                    expr: Box::new(parse_expr_node(
                        inner,
                        1,
                        next_call_id,
                        calls,
                        call_counters,
                        current_fn,
                        symbols,
                    )?),
                    span: expr.span(),
                })
            }
            UnOp::Not(_) => {
                if expected_arity != 1 {
                    return Err(syn::Error::new_spanned(expr, "logical not produces one output"));
                }
                Ok(ExprNode::Not {
                    expr: Box::new(parse_expr_node(
                        inner,
                        1,
                        next_call_id,
                        calls,
                        call_counters,
                        current_fn,
                        symbols,
                    )?),
                    span: expr.span(),
                })
            }
            _ => Err(syn::Error::new_spanned(
                expr,
                "unsupported unary operator in #[module]",
            )),
        },
        Expr::Tuple(_) => Err(syn::Error::new_spanned(
            expr,
            "tuple values are only allowed in let destructuring and tail returns",
        )),
        _ => Err(syn::Error::new_spanned(
            expr,
            "unsupported expression inside #[module]",
        )),
    }
}

fn parse_ref_expr(
    path: &ExprPath,
    expected_arity: usize,
    symbols: &HashMap<String, Symbol>,
) -> syn::Result<ExprNode> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "a single value cannot satisfy a multi-output binding",
        ));
    }
    if path.qself.is_some() || path.path.segments.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "value references must be simple identifiers",
        ));
    }
    let ident = path.path.segments[0].ident.clone();
    if !symbols.contains_key(&ident.to_string()) {
        return Err(syn::Error::new_spanned(path, "unknown identifier"));
    }
    Ok(ExprNode::Ref(ident))
}

fn parse_call_expr(
    call: &ExprCall,
    expected_arity: usize,
    next_call_id: &mut usize,
    calls: &mut BTreeMap<usize, CallInfo>,
    call_counters: &mut HashMap<String, usize>,
    current_fn: &Ident,
    symbols: &HashMap<String, Symbol>,
) -> syn::Result<ExprNode> {
    let Expr::Path(path) = call.func.as_ref() else {
        return Err(syn::Error::new_spanned(
            &call.func,
            "the callee must be a plain path",
        ));
    };
    if path.qself.is_some() {
        return Err(syn::Error::new_spanned(
            path,
            "qualified call paths are not supported",
        ));
    }
    let callee_ident = path.path.segments.last().unwrap().ident.clone();
    if callee_ident == *current_fn {
        return Err(syn::Error::new_spanned(
            path,
            "recursive module calls are not supported in v0.1",
        ));
    }

    let mut args = Vec::new();
    for arg in &call.args {
        args.push(parse_expr_node(
            arg,
            1,
            next_call_id,
            calls,
            call_counters,
            current_fn,
            symbols,
        )?);
    }

    match callee_ident.to_string().as_str() {
        "delta" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(path, "delta produces one output"));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "delta expects exactly one argument",
                ));
            }
            let depth = util::parse_const_generic(&path.path)?;
            let lag_expr = register_call_expr(
                CallKind::Lag {
                    depth: depth.clone(),
                },
                vec![args[0].clone()],
                syn::parse_quote!(lag),
                1,
                next_call_id,
                calls,
                call_counters,
                symbols,
                call.span(),
            )?;
            return Ok(ExprNode::Binary {
                op: BinOpKind::Sub,
                lhs: Box::new(args[0].clone()),
                rhs: Box::new(lag_expr),
                span: call.span(),
            });
        }
        "returns" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(path, "returns produces one output"));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "returns expects exactly one argument",
                ));
            }
            let depth = util::parse_const_generic(&path.path)?;
            if depth.base10_parse::<usize>()? == 0 {
                return Err(syn::Error::new_spanned(path, "returns::<0> is not allowed"));
            }
            return register_call_expr(
                CallKind::Returns { depth },
                vec![args[0].clone()],
                syn::parse_quote!(returns),
                1,
                next_call_id,
                calls,
                call_counters,
                symbols,
                call.span(),
            );
        }
        _ => {}
    }

    let kind = parse_call_kind(&path.path, &call.args, expected_arity)?;
    register_call_expr(
        kind,
        args,
        path.path.clone(),
        expected_arity,
        next_call_id,
        calls,
        call_counters,
        symbols,
        call.span(),
    )
}

fn register_call_expr(
    kind: CallKind,
    args: Vec<ExprNode>,
    callee_path: Path,
    output_count: usize,
    next_call_id: &mut usize,
    calls: &mut BTreeMap<usize, CallInfo>,
    call_counters: &mut HashMap<String, usize>,
    symbols: &HashMap<String, Symbol>,
    span: Span,
) -> syn::Result<ExprNode> {
    let call_id = *next_call_id;
    *next_call_id += 1;

    let key = match &kind {
        CallKind::Lag { .. } => "lag".to_string(),
        CallKind::Returns { .. } => "returns".to_string(),
        CallKind::Hold { .. } => "hold".to_string(),
        CallKind::WindowSum { .. } => "window_sum".to_string(),
        CallKind::Rolling { op, .. } => match op {
            RollingKind::Sum => "ts_sum".to_string(),
            RollingKind::Mean => "ts_mean".to_string(),
            RollingKind::Std => "ts_std".to_string(),
            RollingKind::Min => "ts_min".to_string(),
            RollingKind::Max => "ts_max".to_string(),
            RollingKind::Product => "ts_product".to_string(),
            RollingKind::Rank => "ts_rank".to_string(),
            RollingKind::ArgMax => "ts_argmax".to_string(),
            RollingKind::ArgMin => "ts_argmin".to_string(),
            RollingKind::Ema => "ema".to_string(),
            RollingKind::DecayLinear => "ts_decay_linear".to_string(),
        },
        CallKind::PairRolling { op, .. } => match op {
            PairRollingKind::Corr => "ts_corr".to_string(),
            PairRollingKind::Cov => "ts_cov".to_string(),
        },
        CallKind::Cumulative { op } => match op {
            CumulativeKind::Sum => "cum_sum".to_string(),
            CumulativeKind::Product => "cum_prod".to_string(),
            CumulativeKind::Min => "cum_min".to_string(),
            CumulativeKind::Max => "cum_max".to_string(),
        },
        CallKind::Select => "select".to_string(),
        CallKind::UnaryMath { op } => match op {
            UnaryMathKind::Abs => "abs".to_string(),
            UnaryMathKind::Log => "log".to_string(),
            UnaryMathKind::Sign => "sign".to_string(),
            UnaryMathKind::Sqrt => "sqrt".to_string(),
            UnaryMathKind::Floor => "floor".to_string(),
            UnaryMathKind::Ceil => "ceil".to_string(),
        },
        CallKind::BinaryMath { op } => match op {
            BinaryMathKind::Pow => "pow".to_string(),
            BinaryMathKind::Min => "min".to_string(),
            BinaryMathKind::Max => "max".to_string(),
        },
        CallKind::Module => callee_path.segments.last().unwrap().ident.to_string(),
    };
    let counter = call_counters.entry(key.clone()).or_insert(0);
    let field_ident = format_ident!("{}_{}", util::snake_case(&key), *counter);
    *counter += 1;

    let (stream_args, scalar_args) = classify_call_args(&args, symbols);
    calls.insert(
        call_id,
        CallInfo {
            field_ident,
            kind: kind.clone(),
            callee_path,
            output_domains: vec![None; output_count],
            output_types: vec![None; output_count],
            stream_arg_summaries: vec![CachedExprSummary::default(); stream_args.len()],
            stream_args,
            scalar_args,
        },
    );

    Ok(ExprNode::Call(CallNode {
        id: call_id,
        kind,
        args,
        span,
    }))
}

fn classify_call_args(
    args: &[ExprNode],
    symbols: &HashMap<String, Symbol>,
) -> (Vec<usize>, Vec<usize>) {
    let mut streams = Vec::new();
    let mut scalars = Vec::new();
    for (idx, arg) in args.iter().enumerate() {
        if util::expr_is_scalar(arg, symbols) {
            scalars.push(idx);
        } else {
            streams.push(idx);
        }
    }
    (streams, scalars)
}

fn parse_call_kind(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
) -> syn::Result<CallKind> {
    let name = path.segments.last().unwrap().ident.to_string();
    match name.as_str() {
        "lag" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(path, "lag produces one output"));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "lag expects exactly one argument",
                ));
            }
            let depth = util::parse_const_generic(path)?;
            if depth.base10_parse::<usize>()? == 0 {
                return Err(syn::Error::new_spanned(path, "lag::<0> is not allowed"));
            }
            Ok(CallKind::Lag { depth })
        }
        "returns" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(path, "returns produces one output"));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "returns expects exactly one argument",
                ));
            }
            let depth = util::parse_const_generic(path)?;
            if depth.base10_parse::<usize>()? == 0 {
                return Err(syn::Error::new_spanned(path, "returns::<0> is not allowed"));
            }
            Ok(CallKind::Returns { depth })
        }
        "hold" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(path, "hold produces one output"));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "hold expects exactly one argument",
                ));
            }
            let to_domain = util::parse_type_generic(path)?;
            Ok(CallKind::Hold {
                to_key: util::type_key(&to_domain),
                to_domain,
            })
        }
        "window_sum" => {
            if expected_arity != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "window_sum produces one output",
                ));
            }
            if args.len() != 1 {
                return Err(syn::Error::new_spanned(
                    path,
                    "window_sum expects exactly one argument",
                ));
            }
            let to_domain = util::parse_type_generic(path)?;
            Ok(CallKind::WindowSum {
                to_key: util::type_key(&to_domain),
                to_domain,
            })
        }
        "ts_sum" => parse_rolling(path, args, expected_arity, RollingKind::Sum),
        "ts_mean" => parse_rolling(path, args, expected_arity, RollingKind::Mean),
        "ts_std" => parse_rolling(path, args, expected_arity, RollingKind::Std),
        "ts_min" => parse_rolling(path, args, expected_arity, RollingKind::Min),
        "ts_max" => parse_rolling(path, args, expected_arity, RollingKind::Max),
        "ts_product" => parse_rolling(path, args, expected_arity, RollingKind::Product),
        "ts_rank" => parse_rolling(path, args, expected_arity, RollingKind::Rank),
        "ts_argmax" => parse_rolling(path, args, expected_arity, RollingKind::ArgMax),
        "ts_argmin" => parse_rolling(path, args, expected_arity, RollingKind::ArgMin),
        "ema" => parse_rolling(path, args, expected_arity, RollingKind::Ema),
        "ts_decay_linear" => parse_rolling(path, args, expected_arity, RollingKind::DecayLinear),
        "ts_corr" => parse_pair_rolling(path, args, expected_arity, PairRollingKind::Corr),
        "ts_cov" => parse_pair_rolling(path, args, expected_arity, PairRollingKind::Cov),
        "cum_sum" => parse_cumulative(path, args, expected_arity, CumulativeKind::Sum),
        "cum_prod" => parse_cumulative(path, args, expected_arity, CumulativeKind::Product),
        "cum_min" => parse_cumulative(path, args, expected_arity, CumulativeKind::Min),
        "cum_max" => parse_cumulative(path, args, expected_arity, CumulativeKind::Max),
        "select" => parse_select(path, args, expected_arity),
        "abs" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Abs),
        "log" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Log),
        "sign" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Sign),
        "sqrt" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Sqrt),
        "floor" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Floor),
        "ceil" => parse_unary_math(path, args, expected_arity, UnaryMathKind::Ceil),
        "pow" => parse_binary_math(path, args, expected_arity, BinaryMathKind::Pow),
        "min" => parse_binary_math(path, args, expected_arity, BinaryMathKind::Min),
        "max" => parse_binary_math(path, args, expected_arity, BinaryMathKind::Max),
        _ => Ok(CallKind::Module),
    }
}

fn parse_rolling(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
    op: RollingKind,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "rolling primitives produce one output",
        ));
    }
    if args.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "rolling primitives expect exactly one argument",
        ));
    }
    let depth = util::parse_const_generic(path)?;
    if depth.base10_parse::<usize>()? == 0 {
        return Err(syn::Error::new_spanned(
            path,
            "rolling windows require a positive size",
        ));
    }
    Ok(CallKind::Rolling { op, depth })
}

fn parse_pair_rolling(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
    op: PairRollingKind,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "pair rolling primitives produce one output",
        ));
    }
    if args.len() != 2 {
        return Err(syn::Error::new_spanned(
            path,
            "pair rolling primitives expect exactly two arguments",
        ));
    }
    let depth = util::parse_const_generic(path)?;
    if depth.base10_parse::<usize>()? == 0 {
        return Err(syn::Error::new_spanned(
            path,
            "rolling windows require a positive size",
        ));
    }
    Ok(CallKind::PairRolling { op, depth })
}

fn parse_unary_math(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
    op: UnaryMathKind,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "unary math produces one output",
        ));
    }
    if util::has_generics(path) {
        return Err(syn::Error::new_spanned(
            path,
            "unary math callables do not accept generics",
        ));
    }
    if args.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "unary math callables expect exactly one argument",
        ));
    }
    Ok(CallKind::UnaryMath { op })
}

fn parse_select(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(path, "select produces one output"));
    }
    if util::has_generics(path) {
        return Err(syn::Error::new_spanned(
            path,
            "select does not accept generics",
        ));
    }
    if args.len() != 3 {
        return Err(syn::Error::new_spanned(
            path,
            "select expects exactly three arguments",
        ));
    }
    Ok(CallKind::Select)
}

fn parse_cumulative(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
    op: CumulativeKind,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "cumulative primitives produce one output",
        ));
    }
    if util::has_generics(path) {
        return Err(syn::Error::new_spanned(
            path,
            "cumulative primitives do not accept generics",
        ));
    }
    if args.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "cumulative primitives expect exactly one argument",
        ));
    }
    Ok(CallKind::Cumulative { op })
}

fn parse_binary_math(
    path: &Path,
    args: &Punctuated<Expr, Token![,]>,
    expected_arity: usize,
    op: BinaryMathKind,
) -> syn::Result<CallKind> {
    if expected_arity != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "binary math produces one output",
        ));
    }
    if util::has_generics(path) {
        return Err(syn::Error::new_spanned(
            path,
            "binary math callables do not accept generics",
        ));
    }
    if args.len() != 2 {
        return Err(syn::Error::new_spanned(
            path,
            "binary math callables expect exactly two arguments",
        ));
    }
    Ok(CallKind::BinaryMath { op })
}
