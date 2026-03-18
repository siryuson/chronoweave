use super::*;

pub(super) struct ExprSummary {
    pub(super) domain_key: Option<String>,
    pub(super) domain_ty: Option<Type>,
    pub(super) type_key: Option<String>,
    pub(super) value_ty: Option<Type>,
    pub(super) scalar_only: bool,
}

pub(super) fn infer_types_and_domains(spec: &mut ModuleSpec) -> syn::Result<()> {
    for (idx, (value_ty, domain_key)) in spec.return_types.iter().enumerate() {
        let type_key = util::type_key(value_ty);
        spec.types
            .entry(type_key.clone())
            .or_insert(value_ty.clone());
        propagate_expected_to_return(
            &spec.returns,
            idx,
            domain_key,
            &type_key,
            &spec.symbols,
            &mut spec.binding_slots,
            &mut spec.calls,
        )?;
    }

    for _ in 0..32 {
        let mut changed = false;
        for (binding_idx, binding) in spec.bindings.iter().enumerate() {
            for output_idx in 0..binding.outputs.len() {
                let expected_domain = spec.binding_slots[binding_idx][output_idx]
                    .domain_key
                    .clone();
                let expected_type = spec.binding_slots[binding_idx][output_idx].type_key.clone();

                let summary = infer_expr_output(
                    &binding.expr,
                    output_idx,
                    expected_domain.as_deref(),
                    expected_type.as_deref(),
                    &spec.symbols,
                    &spec.binding_slots,
                    &spec.calls,
                )?;

                if let Some(domain_key) = summary.domain_key {
                    if spec.binding_slots[binding_idx][output_idx]
                        .domain_key
                        .as_deref()
                        != Some(domain_key.as_str())
                    {
                        spec.binding_slots[binding_idx][output_idx].domain_key =
                            Some(domain_key.clone());
                        if let Some(ty) = summary.domain_ty {
                            spec.domains.entry(domain_key).or_insert(ty);
                        }
                        changed = true;
                    }
                }

                if let Some(type_key) = summary.type_key {
                    if spec.binding_slots[binding_idx][output_idx]
                        .type_key
                        .as_deref()
                        != Some(type_key.as_str())
                    {
                        spec.binding_slots[binding_idx][output_idx].type_key =
                            Some(type_key.clone());
                        if let Some(ty) = summary.value_ty {
                            spec.types.entry(type_key).or_insert(ty);
                        }
                        changed = true;
                    }
                }

                let after_domain = spec.binding_slots[binding_idx][output_idx]
                    .domain_key
                    .clone();
                let after_type = spec.binding_slots[binding_idx][output_idx].type_key.clone();
                propagate_expected_to_expr(
                    &binding.expr,
                    output_idx,
                    after_domain.as_deref(),
                    after_type.as_deref(),
                    &spec.symbols,
                    &mut spec.binding_slots,
                    &mut spec.calls,
                )?;
            }
        }

        if !changed {
            break;
        }
    }

    for (idx, binding) in spec.bindings.iter().enumerate() {
        for output_idx in 0..binding.outputs.len() {
            if spec.binding_slots[idx][output_idx].domain_key.is_none() {
                return Err(syn::Error::new(
                    binding.span,
                    "could not infer the domain of a live stream binding",
                ));
            }
            if spec.binding_slots[idx][output_idx].type_key.is_none() {
                return Err(syn::Error::new(
                    binding.span,
                    "could not infer the value type of a live stream binding",
                ));
            }
        }
    }

    cache_call_stream_arg_summaries(spec)?;

    Ok(())
}

fn cache_call_stream_arg_summaries(spec: &mut ModuleSpec) -> syn::Result<()> {
    let call_ids = spec.calls.keys().copied().collect::<Vec<_>>();
    for call_id in call_ids {
        let summaries = {
            let call = spec.calls.get(&call_id).unwrap();
            let mut summaries = Vec::with_capacity(call.stream_args.len());
            for &arg_idx in &call.stream_args {
                let arg_expr = util::find_call_arg(spec, call, arg_idx)?;
                let summary = infer_expr_output(
                    arg_expr,
                    0,
                    None,
                    None,
                    &spec.symbols,
                    &spec.binding_slots,
                    &spec.calls,
                )?;
                summaries.push(CachedExprSummary {
                    domain_key: summary.domain_key,
                    type_key: summary.type_key,
                });
            }
            summaries
        };

        spec.calls.get_mut(&call_id).unwrap().stream_arg_summaries = summaries;
    }
    Ok(())
}

pub(super) fn analyze_liveness_and_domains(spec: &ModuleSpec) -> syn::Result<Analysis> {
    let mut live_stream_inputs = HashSet::new();
    let mut binding_live_outputs = spec.binding_slots.clone();

    match &spec.returns {
        ReturnExpr::Single(expr) => {
            let (value_ty, domain_key) = &spec.return_types[0];
            mark_live_from_expr(
                expr,
                Some(domain_key),
                Some(&util::type_key(value_ty)),
                &spec.symbols,
                &spec.bindings,
                &mut binding_live_outputs,
                &mut live_stream_inputs,
            )?;
        }
        ReturnExpr::Tuple(exprs) => {
            for (idx, expr) in exprs.iter().enumerate() {
                let (value_ty, domain_key) = &spec.return_types[idx];
                mark_live_from_expr(
                    expr,
                    Some(domain_key),
                    Some(&util::type_key(value_ty)),
                    &spec.symbols,
                    &spec.bindings,
                    &mut binding_live_outputs,
                    &mut live_stream_inputs,
                )?;
            }
        }
    }

    let mut bindings = Vec::new();
    let mut relevant_domains = BTreeMap::<String, ()>::new();
    for param in &spec.params {
        if let Param::Stream(param) = param {
            if live_stream_inputs.contains(&param.name.to_string()) {
                relevant_domains.insert(param.domain_key.clone(), ());
            }
        }
    }

    for (binding_idx, binding) in spec.bindings.iter().enumerate() {
        let mut active_domains = HashSet::new();
        let mut live = false;
        for output_idx in 0..binding.outputs.len() {
            if binding_live_outputs[binding_idx][output_idx].live {
                live = true;
            }
        }
        if live {
            collect_active_domains(
                &binding.expr,
                &binding_live_outputs[binding_idx],
                &spec.symbols,
                &spec.binding_slots,
                &mut active_domains,
            )?;
            for domain in &active_domains {
                relevant_domains.insert(domain.clone(), ());
            }
        }
        bindings.push(BindingAnalysis {
            outputs: binding_live_outputs[binding_idx].clone(),
            active_domains,
            live,
        });
    }

    Ok(Analysis {
        bindings,
        live_stream_inputs,
        relevant_domains: relevant_domains.into_keys().collect(),
    })
}

pub(super) fn infer_expr_output(
    expr: &ExprNode,
    output_idx: usize,
    expected_domain: Option<&str>,
    expected_type: Option<&str>,
    symbols: &HashMap<String, Symbol>,
    binding_slots: &[Vec<OutputSlot>],
    calls: &BTreeMap<usize, CallInfo>,
) -> syn::Result<ExprSummary> {
    match expr {
        ExprNode::Ref(ident) => {
            let symbol = symbols.get(&ident.to_string()).unwrap();
            match &symbol.kind {
                SymbolKind::StreamParam(param) => Ok(ExprSummary {
                    domain_key: Some(param.domain_key.clone()),
                    domain_ty: Some(param.domain_ty.clone()),
                    type_key: Some(util::type_key(&param.value_ty)),
                    value_ty: Some(param.value_ty.clone()),
                    scalar_only: false,
                }),
                SymbolKind::ScalarParam(param) => Ok(ExprSummary {
                    domain_key: expected_domain.map(|s| s.to_string()),
                    domain_ty: None,
                    type_key: Some(util::type_key(&param.ty)),
                    value_ty: Some(param.ty.clone()),
                    scalar_only: true,
                }),
                SymbolKind::BindingOutput {
                    binding_idx,
                    output_idx,
                } => {
                    let slot = &binding_slots[*binding_idx][*output_idx];
                    Ok(ExprSummary {
                        domain_key: slot
                            .domain_key
                            .clone()
                            .or_else(|| expected_domain.map(str::to_string)),
                        domain_ty: None,
                        type_key: slot
                            .type_key
                            .clone()
                            .or_else(|| expected_type.map(str::to_string)),
                        value_ty: None,
                        scalar_only: false,
                    })
                }
            }
        }
        ExprNode::Literal(lit) => Ok(ExprSummary {
            domain_key: expected_domain.map(str::to_string),
            domain_ty: None,
            type_key: expected_type.map(str::to_string),
            value_ty: util::infer_literal_value_type(lit),
            scalar_only: true,
        }),
        ExprNode::Paren(inner) => infer_expr_output(
            inner,
            output_idx,
            expected_domain,
            expected_type,
            symbols,
            binding_slots,
            calls,
        ),
        ExprNode::Neg { expr, .. } => infer_expr_output(
            expr,
            output_idx,
            expected_domain,
            expected_type,
            symbols,
            binding_slots,
            calls,
        ),
        ExprNode::Not { expr, .. } => {
            let inner = infer_expr_output(
                expr,
                output_idx,
                expected_domain,
                Some("bool"),
                symbols,
                binding_slots,
                calls,
            )?;
            Ok(ExprSummary {
                domain_key: inner
                    .domain_key
                    .or_else(|| expected_domain.map(str::to_string)),
                domain_ty: inner.domain_ty,
                type_key: Some("bool".to_string()),
                value_ty: Some(syn::parse_quote!(bool)),
                scalar_only: inner.scalar_only,
            })
        }
        ExprNode::Cast { expr, ty, .. } => {
            let inner = infer_expr_output(
                expr,
                output_idx,
                expected_domain,
                None,
                symbols,
                binding_slots,
                calls,
            )?;
            Ok(ExprSummary {
                domain_key: inner
                    .domain_key
                    .or_else(|| expected_domain.map(str::to_string)),
                domain_ty: inner.domain_ty,
                type_key: Some(util::type_key(ty)),
                value_ty: Some(ty.clone()),
                scalar_only: inner.scalar_only,
            })
        }
        ExprNode::Binary { op, lhs, rhs, .. } => {
            let operand_expected_type = match op {
                BinOpKind::Add | BinOpKind::Sub | BinOpKind::Mul | BinOpKind::Div => expected_type,
                BinOpKind::And | BinOpKind::Or => Some("bool"),
                BinOpKind::Lt
                | BinOpKind::Le
                | BinOpKind::Gt
                | BinOpKind::Ge
                | BinOpKind::Eq
                | BinOpKind::Ne => None,
            };
            let lhs = infer_expr_output(
                lhs,
                0,
                expected_domain,
                operand_expected_type,
                symbols,
                binding_slots,
                calls,
            )?;
            let rhs = infer_expr_output(
                rhs,
                0,
                expected_domain,
                operand_expected_type,
                symbols,
                binding_slots,
                calls,
            )?;
            let domain_key = lhs
                .domain_key
                .clone()
                .or_else(|| rhs.domain_key.clone())
                .or_else(|| expected_domain.map(str::to_string));
            let (type_key, value_ty) = match op {
                BinOpKind::Add | BinOpKind::Sub | BinOpKind::Mul | BinOpKind::Div => (
                    lhs.type_key
                        .clone()
                        .filter(|_| !lhs.scalar_only || !rhs.scalar_only)
                        .or_else(|| rhs.type_key.clone())
                        .or_else(|| expected_type.map(str::to_string)),
                    lhs.value_ty.clone().or(rhs.value_ty.clone()),
                ),
                BinOpKind::Lt
                | BinOpKind::Le
                | BinOpKind::Gt
                | BinOpKind::Ge
                | BinOpKind::Eq
                | BinOpKind::Ne
                | BinOpKind::And
                | BinOpKind::Or => (Some("bool".to_string()), Some(syn::parse_quote!(bool))),
            };
            Ok(ExprSummary {
                domain_key,
                domain_ty: lhs.domain_ty.or(rhs.domain_ty),
                type_key,
                value_ty,
                scalar_only: lhs.scalar_only && rhs.scalar_only,
            })
        }
        ExprNode::Call(call) => match &call.kind {
            CallKind::Lag { .. } | CallKind::Returns { .. } => infer_expr_output(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            ),
            CallKind::Hold { to_key, to_domain } => {
                let arg = infer_expr_output(
                    &call.args[0],
                    0,
                    None,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                Ok(ExprSummary {
                    domain_key: Some(to_key.clone()),
                    domain_ty: Some(to_domain.clone()),
                    type_key: arg.type_key.or_else(|| expected_type.map(str::to_string)),
                    value_ty: arg.value_ty,
                    scalar_only: false,
                })
            }
            CallKind::WindowSum { to_key, to_domain } => {
                let arg = infer_expr_output(
                    &call.args[0],
                    0,
                    None,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                Ok(ExprSummary {
                    domain_key: Some(to_key.clone()),
                    domain_ty: Some(to_domain.clone()),
                    type_key: arg.type_key.or_else(|| expected_type.map(str::to_string)),
                    value_ty: arg.value_ty,
                    scalar_only: false,
                })
            }
            CallKind::Rolling { .. } | CallKind::Cumulative { .. } => infer_expr_output(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            ),
            CallKind::PairRolling { .. } => {
                let lhs = infer_expr_output(
                    &call.args[0],
                    0,
                    expected_domain,
                    None,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                let rhs = infer_expr_output(
                    &call.args[1],
                    0,
                    expected_domain,
                    None,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                Ok(ExprSummary {
                    domain_key: lhs
                        .domain_key
                        .clone()
                        .or_else(|| rhs.domain_key.clone())
                        .or_else(|| expected_domain.map(str::to_string)),
                    domain_ty: lhs.domain_ty.or(rhs.domain_ty),
                    type_key: Some("f64".to_string()),
                    value_ty: Some(syn::parse_quote!(f64)),
                    scalar_only: false,
                })
            }
            CallKind::Select => {
                let cond = infer_expr_output(
                    &call.args[0],
                    0,
                    expected_domain,
                    Some("bool"),
                    symbols,
                    binding_slots,
                    calls,
                )?;
                let lhs = infer_expr_output(
                    &call.args[1],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                let rhs = infer_expr_output(
                    &call.args[2],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                Ok(ExprSummary {
                    domain_key: cond
                        .domain_key
                        .clone()
                        .or_else(|| lhs.domain_key.clone())
                        .or_else(|| rhs.domain_key.clone())
                        .or_else(|| expected_domain.map(str::to_string)),
                    domain_ty: lhs.domain_ty.or(rhs.domain_ty).or(cond.domain_ty),
                    type_key: lhs
                        .type_key
                        .clone()
                        .or_else(|| rhs.type_key.clone())
                        .or_else(|| expected_type.map(str::to_string)),
                    value_ty: lhs.value_ty.or(rhs.value_ty),
                    scalar_only: cond.scalar_only && lhs.scalar_only && rhs.scalar_only,
                })
            }
            CallKind::UnaryMath { .. } => infer_expr_output(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            ),
            CallKind::BinaryMath { .. } => {
                let lhs = infer_expr_output(
                    &call.args[0],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                let rhs = infer_expr_output(
                    &call.args[1],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                Ok(ExprSummary {
                    domain_key: lhs
                        .domain_key
                        .clone()
                        .or_else(|| rhs.domain_key.clone())
                        .or_else(|| expected_domain.map(str::to_string)),
                    domain_ty: lhs.domain_ty.or(rhs.domain_ty),
                    type_key: lhs
                        .type_key
                        .clone()
                        .filter(|_| !lhs.scalar_only || !rhs.scalar_only)
                        .or_else(|| rhs.type_key.clone())
                        .or_else(|| expected_type.map(str::to_string)),
                    value_ty: lhs.value_ty.or(rhs.value_ty),
                    scalar_only: lhs.scalar_only && rhs.scalar_only,
                })
            }
            CallKind::Module => {
                let info = calls.get(&call.id).unwrap();
                Ok(ExprSummary {
                    domain_key: info.output_domains[output_idx]
                        .clone()
                        .or_else(|| expected_domain.map(str::to_string)),
                    domain_ty: None,
                    type_key: info.output_types[output_idx]
                        .clone()
                        .or_else(|| expected_type.map(str::to_string)),
                    value_ty: None,
                    scalar_only: false,
                })
            }
        },
    }
}

fn propagate_expected_to_return(
    returns: &ReturnExpr,
    idx: usize,
    domain_key: &str,
    type_key: &str,
    symbols: &HashMap<String, Symbol>,
    binding_slots: &mut [Vec<OutputSlot>],
    calls: &mut BTreeMap<usize, CallInfo>,
) -> syn::Result<()> {
    match returns {
        ReturnExpr::Single(expr) => propagate_expected_to_expr(
            expr,
            0,
            Some(domain_key),
            Some(type_key),
            symbols,
            binding_slots,
            calls,
        ),
        ReturnExpr::Tuple(exprs) => propagate_expected_to_expr(
            &exprs[idx],
            0,
            Some(domain_key),
            Some(type_key),
            symbols,
            binding_slots,
            calls,
        ),
    }
}

fn propagate_expected_to_expr(
    expr: &ExprNode,
    output_idx: usize,
    expected_domain: Option<&str>,
    expected_type: Option<&str>,
    symbols: &HashMap<String, Symbol>,
    binding_slots: &mut [Vec<OutputSlot>],
    calls: &mut BTreeMap<usize, CallInfo>,
) -> syn::Result<()> {
    match expr {
        ExprNode::Ref(ident) => {
            if let Some(Symbol {
                kind:
                    SymbolKind::BindingOutput {
                        binding_idx,
                        output_idx,
                    },
                ..
            }) = symbols.get(&ident.to_string())
            {
                if binding_slots[*binding_idx][*output_idx].domain_key.is_none() {
                    binding_slots[*binding_idx][*output_idx].domain_key =
                        expected_domain.map(str::to_string);
                }
                if binding_slots[*binding_idx][*output_idx].type_key.is_none() {
                    binding_slots[*binding_idx][*output_idx].type_key =
                        expected_type.map(str::to_string);
                }
            }
        }
        ExprNode::Literal(_) => {}
        ExprNode::Paren(inner) => propagate_expected_to_expr(
            inner,
            output_idx,
            expected_domain,
            expected_type,
            symbols,
            binding_slots,
            calls,
        )?,
        ExprNode::Neg { expr, .. } => propagate_expected_to_expr(
            expr,
            output_idx,
            expected_domain,
            expected_type,
            symbols,
            binding_slots,
            calls,
        )?,
        ExprNode::Not { expr, .. } => propagate_expected_to_expr(
            expr,
            output_idx,
            expected_domain,
            Some("bool"),
            symbols,
            binding_slots,
            calls,
        )?,
        ExprNode::Cast { expr, ty, .. } => {
            let cast_type_key = util::type_key(ty);
            propagate_expected_to_expr(
                expr,
                output_idx,
                expected_domain,
                Some(&cast_type_key),
                symbols,
                binding_slots,
                calls,
            )?
        }
        ExprNode::Binary { op, lhs, rhs, .. } => {
            let operand_expected_type = match op {
                BinOpKind::Add | BinOpKind::Sub | BinOpKind::Mul | BinOpKind::Div => expected_type,
                BinOpKind::And | BinOpKind::Or => Some("bool"),
                BinOpKind::Lt
                | BinOpKind::Le
                | BinOpKind::Gt
                | BinOpKind::Ge
                | BinOpKind::Eq
                | BinOpKind::Ne => None,
            };
            propagate_expected_to_expr(
                lhs,
                0,
                expected_domain,
                operand_expected_type,
                symbols,
                binding_slots,
                calls,
            )?;
            propagate_expected_to_expr(
                rhs,
                0,
                expected_domain,
                operand_expected_type,
                symbols,
                binding_slots,
                calls,
            )?;
        }
        ExprNode::Call(call) => match &call.kind {
            CallKind::Lag { .. } | CallKind::Returns { .. } => propagate_expected_to_expr(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            )?,
            CallKind::Hold { .. } | CallKind::WindowSum { .. } => {
                propagate_expected_to_expr(
                    &call.args[0],
                    0,
                    None,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
            }
            CallKind::Rolling { .. } | CallKind::Cumulative { .. } => propagate_expected_to_expr(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            )?,
            CallKind::PairRolling { .. } => {
                propagate_expected_to_expr(
                    &call.args[0],
                    0,
                    expected_domain,
                    None,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                propagate_expected_to_expr(
                    &call.args[1],
                    0,
                    expected_domain,
                    None,
                    symbols,
                    binding_slots,
                    calls,
                )?;
            }
            CallKind::Select => {
                propagate_expected_to_expr(
                    &call.args[0],
                    0,
                    expected_domain,
                    Some("bool"),
                    symbols,
                    binding_slots,
                    calls,
                )?;
                propagate_expected_to_expr(
                    &call.args[1],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                propagate_expected_to_expr(
                    &call.args[2],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
            }
            CallKind::UnaryMath { .. } => propagate_expected_to_expr(
                &call.args[0],
                0,
                expected_domain,
                expected_type,
                symbols,
                binding_slots,
                calls,
            )?,
            CallKind::BinaryMath { .. } => {
                propagate_expected_to_expr(
                    &call.args[0],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
                propagate_expected_to_expr(
                    &call.args[1],
                    0,
                    expected_domain,
                    expected_type,
                    symbols,
                    binding_slots,
                    calls,
                )?;
            }
            CallKind::Module => {
                let info = calls.get_mut(&call.id).unwrap();
                if info.output_domains[output_idx].is_none() {
                    info.output_domains[output_idx] = expected_domain.map(str::to_string);
                }
                if info.output_types[output_idx].is_none() {
                    info.output_types[output_idx] = expected_type.map(str::to_string);
                }
            }
        },
    }
    Ok(())
}

fn mark_live_from_expr(
    expr: &ExprNode,
    expected_domain: Option<&str>,
    expected_type: Option<&str>,
    symbols: &HashMap<String, Symbol>,
    bindings: &[Binding],
    binding_slots: &mut [Vec<OutputSlot>],
    live_stream_inputs: &mut HashSet<String>,
) -> syn::Result<()> {
    match expr {
        ExprNode::Ref(ident) => {
            let symbol = symbols.get(&ident.to_string()).unwrap();
            match &symbol.kind {
                SymbolKind::StreamParam(_) => {
                    live_stream_inputs.insert(ident.to_string());
                }
                SymbolKind::ScalarParam(_) => {}
                SymbolKind::BindingOutput {
                    binding_idx,
                    output_idx,
                } => {
                    let (was_live, domain_key, type_key) = {
                        let slot = &mut binding_slots[*binding_idx][*output_idx];
                        let was_live = slot.live;
                        slot.live = true;
                        if slot.domain_key.is_none() {
                            slot.domain_key = expected_domain.map(str::to_string);
                        }
                        if slot.type_key.is_none() {
                            slot.type_key = expected_type.map(str::to_string);
                        }
                        (was_live, slot.domain_key.clone(), slot.type_key.clone())
                    };
                    if !was_live {
                        mark_live_from_expr(
                            &bindings[*binding_idx].expr,
                            domain_key.as_deref(),
                            type_key.as_deref(),
                            symbols,
                            bindings,
                            binding_slots,
                            live_stream_inputs,
                        )?;
                    }
                }
            }
        }
        ExprNode::Literal(_) => {}
        ExprNode::Paren(inner) => {
            mark_live_from_expr(
                inner,
                expected_domain,
                expected_type,
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
        }
        ExprNode::Neg { expr, .. } => {
            mark_live_from_expr(
                expr,
                expected_domain,
                expected_type,
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
        }
        ExprNode::Not { expr, .. } => {
            mark_live_from_expr(
                expr,
                expected_domain,
                Some("bool"),
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
        }
        ExprNode::Cast { expr, ty, .. } => {
            let cast_type_key = util::type_key(ty);
            mark_live_from_expr(
                expr,
                expected_domain,
                Some(&cast_type_key),
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
        }
        ExprNode::Binary { lhs, rhs, .. } => {
            mark_live_from_expr(
                lhs,
                expected_domain,
                expected_type,
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
            mark_live_from_expr(
                rhs,
                expected_domain,
                expected_type,
                symbols,
                bindings,
                binding_slots,
                live_stream_inputs,
            )?;
        }
        ExprNode::Call(call) => {
            for arg in &call.args {
                if !util::expr_is_scalar(arg, symbols) {
                    mark_live_from_expr(
                        arg,
                        None,
                        None,
                        symbols,
                        bindings,
                        binding_slots,
                        live_stream_inputs,
                    )?;
                }
            }
        }
    }
    Ok(())
}

fn collect_active_domains(
    expr: &ExprNode,
    output_slots: &[OutputSlot],
    symbols: &HashMap<String, Symbol>,
    binding_slots: &[Vec<OutputSlot>],
    active: &mut HashSet<String>,
) -> syn::Result<()> {
    match expr {
        ExprNode::Ref(ident) => {
            if let Some(symbol) = symbols.get(&ident.to_string()) {
                match &symbol.kind {
                    SymbolKind::StreamParam(param) => {
                        active.insert(param.domain_key.clone());
                    }
                    SymbolKind::BindingOutput {
                        binding_idx,
                        output_idx,
                    } => {
                        if let Some(domain) = &binding_slots[*binding_idx][*output_idx].domain_key {
                            active.insert(domain.clone());
                        }
                    }
                    SymbolKind::ScalarParam(_) => {}
                }
            }
        }
        ExprNode::Literal(_) => {}
        ExprNode::Paren(inner) => {
            collect_active_domains(inner, output_slots, symbols, binding_slots, active)?
        }
        ExprNode::Neg { expr, .. } => {
            collect_active_domains(expr, output_slots, symbols, binding_slots, active)?
        }
        ExprNode::Not { expr, .. } => {
            collect_active_domains(expr, output_slots, symbols, binding_slots, active)?
        }
        ExprNode::Cast { expr, .. } => {
            collect_active_domains(expr, output_slots, symbols, binding_slots, active)?
        }
        ExprNode::Binary { lhs, rhs, .. } => {
            collect_active_domains(lhs, output_slots, symbols, binding_slots, active)?;
            collect_active_domains(rhs, output_slots, symbols, binding_slots, active)?;
        }
        ExprNode::Call(call) => match &call.kind {
            CallKind::Lag { .. }
            | CallKind::Returns { .. }
            | CallKind::Rolling { .. }
            | CallKind::Cumulative { .. } => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
            }
            CallKind::PairRolling { .. } => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
                collect_active_domains(
                    &call.args[1],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
            }
            CallKind::Select => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
                collect_active_domains(
                    &call.args[1],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
                collect_active_domains(
                    &call.args[2],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
            }
            CallKind::Hold { to_key, .. } | CallKind::WindowSum { to_key, .. } => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
                active.insert(to_key.clone());
            }
            CallKind::UnaryMath { .. } => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
            }
            CallKind::BinaryMath { .. } => {
                collect_active_domains(
                    &call.args[0],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
                collect_active_domains(
                    &call.args[1],
                    output_slots,
                    symbols,
                    binding_slots,
                    active,
                )?;
            }
            CallKind::Module => {
                for arg in &call.args {
                    collect_active_domains(arg, output_slots, symbols, binding_slots, active)?;
                }
                for slot in output_slots {
                    if let Some(domain) = &slot.domain_key {
                        active.insert(domain.clone());
                    }
                }
            }
        },
    }
    Ok(())
}
