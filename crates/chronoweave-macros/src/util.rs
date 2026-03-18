use super::*;

pub(super) fn parse_stream_type(ty: &Type) -> syn::Result<Option<(Box<Type>, Box<Type>)>> {
    let Type::Path(TypePath { qself: None, path }) = ty else {
        return Ok(None);
    };
    let segment = path.segments.last().unwrap();
    if segment.ident != "Stream" {
        return Ok(None);
    }
    let PathArguments::AngleBracketed(AngleBracketedGenericArguments { args, .. }) =
        &segment.arguments
    else {
        return Err(syn::Error::new_spanned(
            ty,
            "Stream must use two generic arguments",
        ));
    };
    if args.len() != 2 {
        return Err(syn::Error::new_spanned(
            ty,
            "Stream<T, D> requires two generic arguments",
        ));
    }
    let mut iter = args.iter();
    let GenericArgument::Type(value_ty) = iter.next().unwrap() else {
        return Err(syn::Error::new_spanned(ty, "invalid Stream value type"));
    };
    let GenericArgument::Type(domain_ty) = iter.next().unwrap() else {
        return Err(syn::Error::new_spanned(ty, "invalid Stream domain type"));
    };
    Ok(Some((
        Box::new(value_ty.clone()),
        Box::new(domain_ty.clone()),
    )))
}

pub(super) fn parse_const_generic(path: &Path) -> syn::Result<LitInt> {
    let segment = path.segments.last().unwrap();
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return Err(syn::Error::new_spanned(path, "expected a const generic"));
    };
    if args.args.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "expected exactly one generic argument",
        ));
    }
    let GenericArgument::Const(Expr::Lit(expr)) = args.args.first().unwrap() else {
        return Err(syn::Error::new_spanned(
            path,
            "expected a const generic literal",
        ));
    };
    let syn::Lit::Int(depth) = &expr.lit else {
        return Err(syn::Error::new_spanned(
            path,
            "expected an integer const generic",
        ));
    };
    Ok(depth.clone())
}

pub(super) fn parse_type_generic(path: &Path) -> syn::Result<Type> {
    let segment = path.segments.last().unwrap();
    let PathArguments::AngleBracketed(args) = &segment.arguments else {
        return Err(syn::Error::new_spanned(path, "expected a type generic"));
    };
    if args.args.len() != 1 {
        return Err(syn::Error::new_spanned(
            path,
            "expected exactly one generic argument",
        ));
    }
    let GenericArgument::Type(ty) = args.args.first().unwrap() else {
        return Err(syn::Error::new_spanned(path, "expected a type generic"));
    };
    Ok(ty.clone())
}

pub(super) fn has_generics(path: &Path) -> bool {
    !matches!(path.segments.last().unwrap().arguments, PathArguments::None)
}

pub(super) fn type_key(ty: &Type) -> String {
    quote!(#ty).to_string()
}

pub(super) fn snake_case(name: &str) -> String {
    name.to_string()
}

pub(super) fn pascal_case(name: &str) -> String {
    name.split('_')
        .filter(|part| !part.is_empty())
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => {
                    let mut out = first.to_ascii_uppercase().to_string();
                    out.push_str(chars.as_str());
                    out
                }
                None => String::new(),
            }
        })
        .collect()
}

pub(super) fn child_struct_path(path: &Path) -> syn::Result<Path> {
    let mut child = path.clone();
    let segment = child
        .segments
        .last_mut()
        .ok_or_else(|| syn::Error::new(path.span(), "invalid module call path"))?;
    segment.ident = Ident::new(
        &pascal_case(&segment.ident.to_string()),
        segment.ident.span(),
    );
    Ok(child)
}

pub(super) fn expr_is_scalar(expr: &ExprNode, symbols: &HashMap<String, Symbol>) -> bool {
    match expr {
        ExprNode::Ref(ident) => matches!(
            symbols.get(&ident.to_string()).map(|symbol| &symbol.kind),
            Some(SymbolKind::ScalarParam(_))
        ),
        ExprNode::Literal(_) => true,
        ExprNode::Paren(inner) => expr_is_scalar(inner, symbols),
        ExprNode::Neg { expr, .. } => expr_is_scalar(expr, symbols),
        ExprNode::Not { expr, .. } => expr_is_scalar(expr, symbols),
        ExprNode::Cast { expr, .. } => expr_is_scalar(expr, symbols),
        ExprNode::Binary { lhs, rhs, .. } => {
            expr_is_scalar(lhs, symbols) && expr_is_scalar(rhs, symbols)
        }
        ExprNode::Call(_) => false,
    }
}

pub(super) fn emit_scalar_ctor_expr(expr: &ExprNode) -> syn::Result<TokenStream2> {
    match expr {
        ExprNode::Ref(ident) => Ok(quote!(#ident.clone())),
        ExprNode::Literal(lit) => Ok(quote!(#lit)),
        ExprNode::Paren(inner) => {
            let inner = emit_scalar_ctor_expr(inner)?;
            Ok(quote!((#inner)))
        }
        ExprNode::Neg { expr, .. } => {
            let value = emit_scalar_ctor_expr(expr)?;
            Ok(quote!(-(#value)))
        }
        ExprNode::Not { expr, .. } => {
            let value = emit_scalar_ctor_expr(expr)?;
            Ok(quote!(!(#value)))
        }
        ExprNode::Cast { expr, ty, .. } => {
            let value = emit_scalar_ctor_expr(expr)?;
            Ok(quote!((#value) as #ty))
        }
        ExprNode::Binary { op, lhs, rhs, .. } => {
            let lhs = emit_scalar_ctor_expr(lhs)?;
            let rhs = emit_scalar_ctor_expr(rhs)?;
            let op = match op {
                BinOpKind::Add => quote!(+),
                BinOpKind::Sub => quote!(-),
                BinOpKind::Mul => quote!(*),
                BinOpKind::Div => quote!(/),
                BinOpKind::Lt => quote!(<),
                BinOpKind::Le => quote!(<=),
                BinOpKind::Gt => quote!(>),
                BinOpKind::Ge => quote!(>=),
                BinOpKind::Eq => quote!(==),
                BinOpKind::Ne => quote!(!=),
                BinOpKind::And => quote!(&),
                BinOpKind::Or => quote!(|),
            };
            Ok(quote!((#lhs #op #rhs)))
        }
        ExprNode::Call(call) => Err(syn::Error::new(
            call.span,
            "stateful DSL calls are not supported as scalar constructor arguments",
        )),
    }
}

pub(super) fn infer_literal_value_type(lit: &Lit) -> Option<Type> {
    match lit {
        Lit::Bool(_) => Some(syn::parse_quote!(bool)),
        Lit::Int(_) => Some(syn::parse_quote!(i32)),
        Lit::Float(_) => Some(syn::parse_quote!(f64)),
        Lit::Char(_) => Some(syn::parse_quote!(char)),
        Lit::Str(_) => Some(syn::parse_quote!(&'static str)),
        Lit::Byte(_) => Some(syn::parse_quote!(u8)),
        Lit::ByteStr(_) => Some(syn::parse_quote!(&'static [u8])),
        _ => None,
    }
}

pub(super) fn stream_arg_summary(
    call: &CallInfo,
    stream_arg_idx: usize,
) -> syn::Result<&CachedExprSummary> {
    call.stream_arg_summaries.get(stream_arg_idx).ok_or_else(|| {
        syn::Error::new(
            call.field_ident.span(),
            "internal error: missing cached stream arg summary",
        )
    })
}

pub(super) fn output_slot_value_ty<'a>(
    spec: &'a ModuleSpec,
    slot: &OutputSlot,
    span: Span,
    message: &str,
) -> syn::Result<&'a Type> {
    let type_key = slot
        .type_key
        .as_ref()
        .ok_or_else(|| syn::Error::new(span, message))?;
    spec.types
        .get(type_key)
        .ok_or_else(|| syn::Error::new(span, message))
}

pub(super) fn find_call_arg<'a>(
    spec: &'a ModuleSpec,
    call: &CallInfo,
    idx: usize,
) -> syn::Result<&'a ExprNode> {
    for binding in &spec.bindings {
        if let Some(arg) = find_call_arg_in_expr(&binding.expr, &call.field_ident, idx, &spec.calls)
        {
            return Ok(arg);
        }
    }
    match &spec.returns {
        ReturnExpr::Single(expr) => {
            if let Some(arg) = find_call_arg_in_expr(expr, &call.field_ident, idx, &spec.calls) {
                return Ok(arg);
            }
        }
        ReturnExpr::Tuple(exprs) => {
            for expr in exprs {
                if let Some(arg) = find_call_arg_in_expr(expr, &call.field_ident, idx, &spec.calls)
                {
                    return Ok(arg);
                }
            }
        }
    }
    Err(syn::Error::new(
        call.field_ident.span(),
        "internal error: failed to find call arguments",
    ))
}

fn find_call_arg_in_expr<'a>(
    expr: &'a ExprNode,
    field_ident: &Ident,
    idx: usize,
    calls: &BTreeMap<usize, CallInfo>,
) -> Option<&'a ExprNode> {
    match expr {
        ExprNode::Call(node) => {
            if calls.get(&node.id).map(|info| &info.field_ident) == Some(field_ident) {
                return node.args.get(idx);
            }
            for arg in &node.args {
                if let Some(found) = find_call_arg_in_expr(arg, field_ident, idx, calls) {
                    return Some(found);
                }
            }
            None
        }
        ExprNode::Paren(inner) => find_call_arg_in_expr(inner, field_ident, idx, calls),
        ExprNode::Neg { expr, .. } => find_call_arg_in_expr(expr, field_ident, idx, calls),
        ExprNode::Not { expr, .. } => find_call_arg_in_expr(expr, field_ident, idx, calls),
        ExprNode::Cast { expr, .. } => find_call_arg_in_expr(expr, field_ident, idx, calls),
        ExprNode::Binary { lhs, rhs, .. } => find_call_arg_in_expr(lhs, field_ident, idx, calls)
            .or_else(|| find_call_arg_in_expr(rhs, field_ident, idx, calls)),
        ExprNode::Ref(_) | ExprNode::Literal(_) => None,
    }
}
