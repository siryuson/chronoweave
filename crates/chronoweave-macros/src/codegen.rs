use super::*;

pub(super) fn generate_module(spec: &ModuleSpec, analysis: &Analysis) -> syn::Result<TokenStream2> {
    let ide_fn = generate_ide_module_fn(spec)?;
    let struct_vis = &spec.vis;
    let struct_name = &spec.struct_name;
    let hidden_mod = format_ident!("__chronoweave_{}", spec.fn_name);

    let mut field_decls = Vec::new();
    let mut field_inits = Vec::new();
    for call in spec.calls.values() {
        let field_ident = &call.field_ident;
        match &call.kind {
            CallKind::Lag { depth } | CallKind::Returns { depth } => {
                let summary = util::stream_arg_summary(call, 0)?;
                let domain_ty = spec
                    .domains
                    .get(summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing lag input domain")
                    })?)
                    .unwrap();
                let value_ty = spec
                    .types
                    .get(summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing lag input type")
                    })?)
                    .unwrap();
                field_decls.push(quote! {
                    #field_ident: ::chronoweave::Lag<#domain_ty, #value_ty, #depth>
                });
                field_inits.push(quote! {
                    #field_ident: ::chronoweave::Lag::new()
                });
            }
            CallKind::Hold { to_domain, .. } => {
                let summary = util::stream_arg_summary(call, 0)?;
                let from_domain = spec
                    .domains
                    .get(summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing hold input domain")
                    })?)
                    .unwrap();
                let value_ty = spec
                    .types
                    .get(summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing hold input type")
                    })?)
                    .unwrap();
                field_decls.push(quote! {
                    #field_ident: ::chronoweave::Hold<#from_domain, #to_domain, #value_ty>
                });
                field_inits.push(quote! {
                    #field_ident: ::chronoweave::Hold::new()
                });
            }
            CallKind::WindowSum { to_domain, .. } => {
                let summary = util::stream_arg_summary(call, 0)?;
                let from_domain = spec
                    .domains
                    .get(summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing window_sum input domain")
                    })?)
                    .unwrap();
                let value_ty = spec
                    .types
                    .get(summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing window_sum input type")
                    })?)
                    .unwrap();
                field_decls.push(quote! {
                    #field_ident: ::chronoweave::WindowSum<#from_domain, #to_domain, #value_ty>
                });
                field_inits.push(quote! {
                    #field_ident: ::chronoweave::WindowSum::new()
                });
            }
            CallKind::Rolling { op, depth } => {
                let summary = util::stream_arg_summary(call, 0)?;
                let domain_ty = spec
                    .domains
                    .get(summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing rolling input domain")
                    })?)
                    .unwrap();
                let value_ty = spec
                    .types
                    .get(summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing rolling input type")
                    })?)
                    .unwrap();
                let runtime_ty = match op {
                    RollingKind::Sum => quote!(::chronoweave::TsSum<#domain_ty, #value_ty, #depth>),
                    RollingKind::Mean => {
                        quote!(::chronoweave::TsMean<#domain_ty, #value_ty, #depth>)
                    }
                    RollingKind::Std => quote!(::chronoweave::TsStd<#domain_ty, #value_ty, #depth>),
                    RollingKind::Min => quote!(::chronoweave::TsMin<#domain_ty, #value_ty, #depth>),
                    RollingKind::Max => quote!(::chronoweave::TsMax<#domain_ty, #value_ty, #depth>),
                    RollingKind::Product => {
                        quote!(::chronoweave::TsProduct<#domain_ty, #value_ty, #depth>)
                    }
                    RollingKind::Rank => {
                        quote!(::chronoweave::TsRank<#domain_ty, #value_ty, #depth>)
                    }
                    RollingKind::ArgMax => {
                        quote!(::chronoweave::TsArgMax<#domain_ty, #value_ty, #depth>)
                    }
                    RollingKind::ArgMin => {
                        quote!(::chronoweave::TsArgMin<#domain_ty, #value_ty, #depth>)
                    }
                    RollingKind::Ema => quote!(::chronoweave::Ema<#domain_ty, #value_ty, #depth>),
                    RollingKind::DecayLinear => {
                        quote!(::chronoweave::TsDecayLinear<#domain_ty, #value_ty, #depth>)
                    }
                };
                field_decls.push(quote! {
                    #field_ident: #runtime_ty
                });
                field_inits.push(quote! {
                    #field_ident: <#runtime_ty>::new()
                });
            }
            CallKind::PairRolling { op, depth } => {
                let lhs_summary = util::stream_arg_summary(call, 0)?;
                let rhs_summary = util::stream_arg_summary(call, 1)?;
                let domain_ty = spec
                    .domains
                    .get(lhs_summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing pair rolling input domain")
                    })?)
                    .unwrap();
                let lhs_ty = spec
                    .types
                    .get(lhs_summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing pair rolling lhs type")
                    })?)
                    .unwrap();
                let rhs_ty = spec
                    .types
                    .get(rhs_summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing pair rolling rhs type")
                    })?)
                    .unwrap();
                let runtime_ty = match op {
                    PairRollingKind::Corr => {
                        quote!(::chronoweave::TsCorr<#domain_ty, #lhs_ty, #rhs_ty, #depth>)
                    }
                    PairRollingKind::Cov => {
                        quote!(::chronoweave::TsCov<#domain_ty, #lhs_ty, #rhs_ty, #depth>)
                    }
                };
                field_decls.push(quote! {
                    #field_ident: #runtime_ty
                });
                field_inits.push(quote! {
                    #field_ident: <#runtime_ty>::new()
                });
            }
            CallKind::Cumulative { op } => {
                let summary = util::stream_arg_summary(call, 0)?;
                let domain_ty = spec
                    .domains
                    .get(summary.domain_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing cumulative input domain")
                    })?)
                    .unwrap();
                let value_ty = spec
                    .types
                    .get(summary.type_key.as_ref().ok_or_else(|| {
                        syn::Error::new(call.field_ident.span(), "missing cumulative input type")
                    })?)
                    .unwrap();
                let runtime_ty = match op {
                    CumulativeKind::Sum => quote!(::chronoweave::CumSum<#domain_ty, #value_ty>),
                    CumulativeKind::Product => {
                        quote!(::chronoweave::CumProd<#domain_ty, #value_ty>)
                    }
                    CumulativeKind::Min => quote!(::chronoweave::CumMin<#domain_ty, #value_ty>),
                    CumulativeKind::Max => quote!(::chronoweave::CumMax<#domain_ty, #value_ty>),
                };
                field_decls.push(quote! {
                    #field_ident: #runtime_ty
                });
                field_inits.push(quote! {
                    #field_ident: <#runtime_ty>::new()
                });
            }
            CallKind::Module => {
                let child_ty = util::child_struct_path(&call.callee_path)?;
                let child_args = call
                    .scalar_args
                    .iter()
                    .map(|idx| {
                        let arg_expr = util::find_call_arg(spec, call, *idx).expect("call arg exists");
                        util::emit_scalar_ctor_expr(arg_expr)
                    })
                    .collect::<syn::Result<Vec<_>>>()?;
                field_decls.push(quote! {
                    #field_ident: #child_ty
                });
                field_inits.push(quote! {
                    #field_ident: #child_ty::new(#(#child_args),*)
                });
            }
            CallKind::Select | CallKind::UnaryMath { .. } | CallKind::BinaryMath { .. } => {}
        }
    }

    let scalar_params = spec
        .params
        .iter()
        .filter_map(|param| match param {
            Param::Scalar(s) => Some(s),
            Param::Stream(_) => None,
        })
        .collect::<Vec<_>>();
    let scalar_field_decls = scalar_params
        .iter()
        .map(|param| {
            let name = &param.name;
            let ty = &param.ty;
            quote! { #name: #ty }
        })
        .collect::<Vec<_>>();
    let scalar_ctor_params = scalar_params
        .iter()
        .map(|param| {
            let name = &param.name;
            let ty = &param.ty;
            quote! { #name: #ty }
        })
        .collect::<Vec<_>>();
    let scalar_ctor_inits = scalar_params
        .iter()
        .map(|param| {
            let name = &param.name;
            quote! { #name }
        })
        .collect::<Vec<_>>();
    let mut struct_fields = scalar_field_decls.clone();
    struct_fields.extend(field_decls.clone());
    let mut ctor_fields = scalar_ctor_inits.clone();
    ctor_fields.extend(field_inits.clone());

    let ctor = quote! {
        impl #struct_name {
            pub fn new(#(#scalar_ctor_params),*) -> Self {
                Self {
                    #(#ctor_fields),*
                }
            }

            pub fn on<C>(
                &mut self,
                input: <Self as ::chronoweave::InputOf<C>>::In,
            ) -> <Self as ::chronoweave::OutputOf<C>>::Out
            where
                Self: ::chronoweave::Handles<C>,
            {
                <Self as ::chronoweave::Handles<C>>::on(self, input)
            }
        }
    };

    let mut impls = Vec::new();
    for domain_key in &analysis.relevant_domains {
        let domain_ty = spec
            .domains
            .get(domain_key)
            .ok_or_else(|| syn::Error::new(Span::call_site(), "missing domain type"))?;
        let domain_impls = generate_domain_impl(spec, analysis, domain_key, domain_ty)?;
        impls.push(domain_impls);
    }

    let runtime_mod = quote! {
        mod #hidden_mod {
            use super::*;

            pub struct #struct_name {
                #(#struct_fields),*
            }

            #ctor
            #(#impls)*
        }
    };
    let runtime_use = quote! {
        #struct_vis use #hidden_mod::#struct_name;
    };

    Ok(quote! {
        #[cfg(rust_analyzer)]
        #ide_fn

        #[cfg(not(rust_analyzer))]
        #runtime_mod

        #[cfg(not(rust_analyzer))]
        #runtime_use
    })
}

fn generate_ide_module_fn(spec: &ModuleSpec) -> syn::Result<TokenStream2> {
    let vis = &spec.vis;
    let fn_name = &spec.fn_name;
    let params = spec
        .params
        .iter()
        .map(|param| match param {
            Param::Stream(stream) => {
                let name = &stream.name;
                let value_ty = &stream.value_ty;
                let domain_ty = &stream.domain_ty;
                quote!(#name: ::chronoweave::Stream<#value_ty, #domain_ty>)
            }
            Param::Scalar(scalar) => {
                let name = &scalar.name;
                let ty = &scalar.ty;
                quote!(#name: #ty)
            }
        })
        .collect::<Vec<_>>();
    let ret_ty = if spec.return_types.len() == 1 {
        let (value_ty, domain_key) = &spec.return_types[0];
        let domain_ty = spec.domains.get(domain_key).unwrap();
        quote!(::chronoweave::Stream<#value_ty, #domain_ty>)
    } else {
        let elems = spec
            .return_types
            .iter()
            .map(|(value_ty, domain_key)| {
                let domain_ty = spec.domains.get(domain_key).unwrap();
                quote!(::chronoweave::Stream<#value_ty, #domain_ty>)
            })
            .collect::<Vec<_>>();
        quote!((#(#elems),*))
    };

    let mut body = Vec::new();
    for (binding_idx, binding) in spec.bindings.iter().enumerate() {
        for (output_idx, ident) in binding.outputs.iter().enumerate() {
            let slot = &spec.binding_slots[binding_idx][output_idx];
            let stub_ty = ide_stream_ty_for_slot(spec, slot, ident.span())?;
            body.push(
                quote! { let #ident: #stub_ty = ::chronoweave::Stream::__dsl_stub(); },
            );
        }
    }
    let ret_expr = if spec.return_types.len() == 1 {
        quote!(::chronoweave::Stream::__dsl_stub())
    } else {
        let elems = spec
            .return_types
            .iter()
            .map(|_| quote!(::chronoweave::Stream::__dsl_stub()))
            .collect::<Vec<_>>();
        quote!((#(#elems),*))
    };

    Ok(quote! {
        #vis fn #fn_name(#(#params),*) -> #ret_ty {
            #(#body)*
            #ret_expr
        }
    })
}

fn generate_domain_impl(
    spec: &ModuleSpec,
    analysis: &Analysis,
    domain_key: &str,
    domain_ty: &Type,
) -> syn::Result<TokenStream2> {
    let struct_name = &spec.struct_name;
    let input_streams = spec
        .params
        .iter()
        .filter_map(|param| match param {
            Param::Stream(stream)
                if stream.domain_key == domain_key
                    && analysis
                        .live_stream_inputs
                        .contains(&stream.name.to_string()) =>
            {
                Some(stream)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let export_indices = spec
        .return_types
        .iter()
        .enumerate()
        .filter_map(|(idx, (ty, d))| if d == domain_key { Some((idx, ty)) } else { None })
        .collect::<Vec<_>>();

    let input_ty = aggregate_type(input_streams.iter().map(|p| p.value_ty.clone()).collect());
    let output_ty = aggregate_type(export_indices.iter().map(|(_, ty)| (*ty).clone()).collect());

    let input_binding = emit_input_unpack(&input_streams)?;

    let mut env = HashMap::<String, TokenStream2>::new();
    for (stream_idx, stream) in input_streams.iter().enumerate() {
        let name = internal_input_ident(stream, stream_idx);
        env.insert(stream.name.to_string(), quote!(#name));
    }

    let mut stmts = Vec::new();
    for (binding_idx, binding) in spec.bindings.iter().enumerate() {
        let binding_analysis = &analysis.bindings[binding_idx];
        if !binding_analysis.live || !binding_analysis.active_domains.contains(domain_key) {
            continue;
        }
        let binding_stmts = emit_binding_for_domain(
            binding_idx,
            binding,
            binding_analysis,
            spec,
            domain_key,
            &mut env,
        )?;
        stmts.extend(binding_stmts);
    }

    let ret_expr = emit_return_value(&spec.returns, &spec.return_types, domain_key, &env)?;
    let input_arg = quote!(input);

    Ok(quote! {
        impl ::chronoweave::InputOf<#domain_ty> for #struct_name {
            type In = #input_ty;
        }

        impl ::chronoweave::OutputOf<#domain_ty> for #struct_name {
            type Out = #output_ty;
        }

        impl ::chronoweave::Handles<#domain_ty> for #struct_name {
            fn on(
                &mut self,
                #input_arg: <Self as ::chronoweave::InputOf<#domain_ty>>::In,
            ) -> <Self as ::chronoweave::OutputOf<#domain_ty>>::Out {
                #input_binding
                #(#stmts)*
                #ret_expr
            }
        }
    })
}

fn emit_binding_for_domain(
    binding_idx: usize,
    binding: &Binding,
    binding_analysis: &BindingAnalysis,
    spec: &ModuleSpec,
    domain_key: &str,
    env: &mut HashMap<String, TokenStream2>,
) -> syn::Result<Vec<TokenStream2>> {
    match &binding.expr {
        ExprNode::Call(call) => {
            emit_call_binding(binding_idx, binding, binding_analysis, call, spec, domain_key, env)
        }
        _ => {
            let visible_outputs = binding
                .outputs
                .iter()
                .enumerate()
                .filter_map(|(idx, ident)| {
                    let slot = &binding_analysis.outputs[idx];
                    if slot.live && slot.domain_key.as_deref() == Some(domain_key) {
                        Some((idx, ident))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if visible_outputs.is_empty() {
                return Ok(Vec::new());
            }
            let value = emit_value_expr(&binding.expr, spec, domain_key, env)?;
            let output_idx = visible_outputs[0].0;
            let ident = visible_outputs[0].1;
            let internal_ident = internal_binding_ident(binding, binding_idx, output_idx);
            let value_ty = util::output_slot_value_ty(
                spec,
                &binding_analysis.outputs[output_idx],
                ident.span(),
                "missing binding output type",
            )?;
            env.insert(ident.to_string(), quote!(#internal_ident));
            Ok(vec![quote! { let #internal_ident: #value_ty = #value; }])
        }
    }
}

fn emit_call_binding(
    binding_idx: usize,
    binding: &Binding,
    binding_analysis: &BindingAnalysis,
    call: &CallNode,
    spec: &ModuleSpec,
    domain_key: &str,
    env: &mut HashMap<String, TokenStream2>,
) -> syn::Result<Vec<TokenStream2>> {
    let call_info = spec.calls.get(&call.id).unwrap();
    let field = &call_info.field_ident;
    match &call.kind {
        CallKind::Lag { .. } => {
            if binding_analysis.outputs[0].domain_key.as_deref() != Some(domain_key) {
                return Ok(Vec::new());
            }
            let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
            let ident = &binding.outputs[0];
            let internal_ident = internal_binding_ident(binding, binding_idx, 0);
            let value_ty = util::output_slot_value_ty(
                spec,
                &binding_analysis.outputs[0],
                ident.span(),
                "missing lag output type",
            )?;
            env.insert(ident.to_string(), quote!(#internal_ident));
            Ok(vec![quote! { let #internal_ident: #value_ty = self.#field.on(#arg); }])
        }
        CallKind::Returns { .. } => {
            if binding_analysis.outputs[0].domain_key.as_deref() != Some(domain_key) {
                return Ok(Vec::new());
            }
            let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
            let ident = &binding.outputs[0];
            let internal_ident = internal_binding_ident(binding, binding_idx, 0);
            let arg_ident = internal_temp_ident(binding_idx, 0, "arg");
            let lag_ident = internal_temp_ident(binding_idx, 0, "lag");
            let value_ty = util::output_slot_value_ty(
                spec,
                &binding_analysis.outputs[0],
                ident.span(),
                "missing returns output type",
            )?;
            env.insert(ident.to_string(), quote!(#internal_ident));
            Ok(vec![quote! {
                let #arg_ident = #arg;
                let #lag_ident = self.#field.on(#arg_ident.clone());
                let #internal_ident: #value_ty = (#arg_ident - #lag_ident) / #lag_ident;
            }])
        }
        CallKind::Hold { to_key, .. } => {
            let arg_summary = util::stream_arg_summary(call_info, 0)?;
            if arg_summary.domain_key.as_deref() == Some(domain_key) {
                let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                Ok(vec![quote! { self.#field.on_from(#arg); }])
            } else if to_key == domain_key {
                let ident = &binding.outputs[0];
                let internal_ident = internal_binding_ident(binding, binding_idx, 0);
                let value_ty = util::output_slot_value_ty(
                    spec,
                    &binding_analysis.outputs[0],
                    ident.span(),
                    "missing hold output type",
                )?;
                env.insert(ident.to_string(), quote!(#internal_ident));
                Ok(vec![quote! { let #internal_ident: #value_ty = self.#field.on_to(); }])
            } else {
                Ok(Vec::new())
            }
        }
        CallKind::WindowSum { to_key, .. } => {
            let arg_summary = util::stream_arg_summary(call_info, 0)?;
            if arg_summary.domain_key.as_deref() == Some(domain_key) {
                let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                Ok(vec![quote! { self.#field.on_from(#arg); }])
            } else if to_key == domain_key {
                let ident = &binding.outputs[0];
                let internal_ident = internal_binding_ident(binding, binding_idx, 0);
                let value_ty = util::output_slot_value_ty(
                    spec,
                    &binding_analysis.outputs[0],
                    ident.span(),
                    "missing window_sum output type",
                )?;
                env.insert(ident.to_string(), quote!(#internal_ident));
                Ok(vec![quote! { let #internal_ident: #value_ty = self.#field.on_to(); }])
            } else {
                Ok(Vec::new())
            }
        }
        CallKind::Rolling { .. } | CallKind::Cumulative { .. } => {
            let arg_summary = util::stream_arg_summary(call_info, 0)?;
            if arg_summary.domain_key.as_deref() == Some(domain_key) {
                let ident = &binding.outputs[0];
                let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                let internal_ident = internal_binding_ident(binding, binding_idx, 0);
                let value_ty = util::output_slot_value_ty(
                    spec,
                    &binding_analysis.outputs[0],
                    ident.span(),
                    "missing rolling output type",
                )?;
                env.insert(ident.to_string(), quote!(#internal_ident));
                Ok(vec![quote! { let #internal_ident: #value_ty = self.#field.on(#arg); }])
            } else {
                Ok(Vec::new())
            }
        }
        CallKind::PairRolling { .. } => {
            let lhs_summary = util::stream_arg_summary(call_info, 0)?;
            let rhs_summary = util::stream_arg_summary(call_info, 1)?;
            if lhs_summary.domain_key.as_deref() == Some(domain_key)
                || rhs_summary.domain_key.as_deref() == Some(domain_key)
            {
                let ident = &binding.outputs[0];
                let lhs = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                let rhs = emit_value_expr(&call.args[1], spec, domain_key, env)?;
                let internal_ident = internal_binding_ident(binding, binding_idx, 0);
                let value_ty = util::output_slot_value_ty(
                    spec,
                    &binding_analysis.outputs[0],
                    ident.span(),
                    "missing pair rolling output type",
                )?;
                env.insert(ident.to_string(), quote!(#internal_ident));
                Ok(vec![quote! { let #internal_ident: #value_ty = self.#field.on(#lhs, #rhs); }])
            } else {
                Ok(Vec::new())
            }
        }
        CallKind::Module => {
            let mut stream_args = Vec::new();
            for (summary, idx) in call_info
                .stream_arg_summaries
                .iter()
                .zip(call_info.stream_args.iter())
            {
                if summary.domain_key.as_deref() == Some(domain_key) {
                    stream_args.push(emit_value_expr(&call.args[*idx], spec, domain_key, env)?);
                }
            }
            let input_expr = aggregate_expr(stream_args);

            let visible = binding
                .outputs
                .iter()
                .enumerate()
                .filter_map(|(idx, ident)| {
                    let slot = &binding_analysis.outputs[idx];
                    if slot.live && slot.domain_key.as_deref() == Some(domain_key) {
                        Some((idx, ident.clone()))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();

            if visible.is_empty() {
                let domain_ty = spec.domains.get(domain_key).unwrap();
                return Ok(vec![
                    quote! { let _ = self.#field.on::<#domain_ty>(#input_expr); },
                ]);
            }

            let mut stmts = Vec::new();
            let domain_ty = spec.domains.get(domain_key).unwrap();
            if visible.len() == 1 {
                let output_idx = visible[0].0;
                let ident = &visible[0].1;
                let internal_ident = internal_binding_ident(binding, binding_idx, output_idx);
                let value_ty = util::output_slot_value_ty(
                    spec,
                    &binding_analysis.outputs[output_idx],
                    ident.span(),
                    "missing module output type",
                )?;
                env.insert(ident.to_string(), quote!(#internal_ident));
                stmts.push(
                    quote! { let #internal_ident: #value_ty = self.#field.on::<#domain_ty>(#input_expr); },
                );
            } else {
                let internal_names = visible
                    .iter()
                    .map(|(output_idx, _)| internal_binding_ident(binding, binding_idx, *output_idx))
                    .collect::<Vec<_>>();
                let output_types = visible
                    .iter()
                    .map(|(output_idx, ident)| {
                        util::output_slot_value_ty(
                            spec,
                            &binding_analysis.outputs[*output_idx],
                            ident.span(),
                            "missing module output type",
                        )
                    })
                    .collect::<syn::Result<Vec<_>>>()?;
                for ((_, ident), internal_ident) in visible.iter().zip(internal_names.iter()) {
                    env.insert(ident.to_string(), quote!(#internal_ident));
                }
                stmts.push(
                    quote! { let (#(#internal_names),*): (#(#output_types),*) = self.#field.on::<#domain_ty>(#input_expr); },
                );
            }
            Ok(stmts)
        }
        CallKind::Select | CallKind::UnaryMath { .. } | CallKind::BinaryMath { .. } => {
            let visible_outputs = binding
                .outputs
                .iter()
                .enumerate()
                .filter_map(|(idx, ident)| {
                    let slot = &binding_analysis.outputs[idx];
                    if slot.live && slot.domain_key.as_deref() == Some(domain_key) {
                        Some((idx, ident))
                    } else {
                        None
                    }
                })
                .collect::<Vec<_>>();
            if visible_outputs.is_empty() {
                return Ok(Vec::new());
            }
            let value = emit_value_expr(&binding.expr, spec, domain_key, env)?;
            let output_idx = visible_outputs[0].0;
            let ident = visible_outputs[0].1;
            let internal_ident = internal_binding_ident(binding, binding_idx, output_idx);
            let value_ty = util::output_slot_value_ty(
                spec,
                &binding_analysis.outputs[output_idx],
                ident.span(),
                "missing binding output type",
            )?;
            env.insert(ident.to_string(), quote!(#internal_ident));
            Ok(vec![quote! { let #internal_ident: #value_ty = #value; }])
        }
    }
}

fn emit_value_expr(
    expr: &ExprNode,
    spec: &ModuleSpec,
    domain_key: &str,
    env: &HashMap<String, TokenStream2>,
) -> syn::Result<TokenStream2> {
    match expr {
        ExprNode::Ref(ident) => {
            let symbol = spec.symbols.get(&ident.to_string()).unwrap();
            match &symbol.kind {
                SymbolKind::ScalarParam(param) => {
                    let name = &param.name;
                    Ok(quote!(self.#name.clone()))
                }
                _ => env.get(&ident.to_string()).cloned().ok_or_else(|| {
                    syn::Error::new(ident.span(), "value is not available on this domain")
                }),
            }
        }
        ExprNode::Literal(lit) => Ok(quote!(#lit)),
        ExprNode::Paren(inner) => {
            let inner = emit_value_expr(inner, spec, domain_key, env)?;
            Ok(quote!((#inner)))
        }
        ExprNode::Neg { expr, .. } => {
            let value = emit_value_expr(expr, spec, domain_key, env)?;
            Ok(quote!(-(#value)))
        }
        ExprNode::Not { expr, .. } => {
            let value = emit_value_expr(expr, spec, domain_key, env)?;
            Ok(quote!(!(#value)))
        }
        ExprNode::Cast { expr, ty, .. } => {
            let value = emit_value_expr(expr, spec, domain_key, env)?;
            Ok(quote!((#value) as #ty))
        }
        ExprNode::Binary { op, lhs, rhs, .. } => {
            let lhs = emit_value_expr(lhs, spec, domain_key, env)?;
            let rhs = emit_value_expr(rhs, spec, domain_key, env)?;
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
        ExprNode::Call(call) => {
            let info = spec.calls.get(&call.id).unwrap();
            let field = &info.field_ident;
            match &call.kind {
                CallKind::Lag { .. } => {
                    let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    Ok(quote!(self.#field.on(#arg)))
                }
                CallKind::Returns { .. } => {
                    let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    Ok(quote!({
                        let __arg = #arg;
                        let __lag = self.#field.on(__arg.clone());
                        (__arg - __lag) / __lag
                    }))
                }
                CallKind::Hold { to_key, .. } => {
                    let arg_summary = util::stream_arg_summary(info, 0)?;
                    if arg_summary.domain_key.as_deref() == Some(domain_key) {
                        let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                        Ok(quote!({ self.#field.on_from(#arg); self.#field.on_to() }))
                    } else if to_key == domain_key {
                        Ok(quote!(self.#field.on_to()))
                    } else {
                        Err(syn::Error::new(
                            call.span,
                            "hold is not visible on this domain",
                        ))
                    }
                }
                CallKind::WindowSum { to_key, .. } => {
                    let arg_summary = util::stream_arg_summary(info, 0)?;
                    if arg_summary.domain_key.as_deref() == Some(domain_key) {
                        let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                        Ok(quote!({ self.#field.on_from(#arg); self.#field.on_to() }))
                    } else if to_key == domain_key {
                        Ok(quote!(self.#field.on_to()))
                    } else {
                        Err(syn::Error::new(
                            call.span,
                            "window_sum is not visible on this domain",
                        ))
                    }
                }
                CallKind::Rolling { .. } | CallKind::Cumulative { .. } => {
                    let arg_summary = util::stream_arg_summary(info, 0)?;
                    if arg_summary.domain_key.as_deref() == Some(domain_key) {
                        let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                        Ok(quote!(self.#field.on(#arg)))
                    } else {
                        Err(syn::Error::new(
                            call.span,
                            "rolling primitive is not visible on this domain",
                        ))
                    }
                }
                CallKind::PairRolling { .. } => {
                    let lhs = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    let rhs = emit_value_expr(&call.args[1], spec, domain_key, env)?;
                    Ok(quote!(self.#field.on(#lhs, #rhs)))
                }
                CallKind::Module => {
                    let mut args = Vec::new();
                    for (summary, idx) in info.stream_arg_summaries.iter().zip(info.stream_args.iter())
                    {
                        if summary.domain_key.as_deref() == Some(domain_key) {
                            args.push(emit_value_expr(&call.args[*idx], spec, domain_key, env)?);
                        }
                    }
                    let input = aggregate_expr(args);
                    let domain_ty = spec.domains.get(domain_key).unwrap();
                    Ok(quote!(self.#field.on::<#domain_ty>(#input)))
                }
                CallKind::Select => {
                    let cond = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    let lhs = emit_value_expr(&call.args[1], spec, domain_key, env)?;
                    let rhs = emit_value_expr(&call.args[2], spec, domain_key, env)?;
                    Ok(quote!({
                        let cond = #cond;
                        let lhs = #lhs;
                        let rhs = #rhs;
                        if cond { lhs } else { rhs }
                    }))
                }
                CallKind::UnaryMath { op } => {
                    let arg = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    match op {
                        UnaryMathKind::Abs => Ok(quote!((#arg).abs())),
                        UnaryMathKind::Log => Ok(quote!((#arg).ln())),
                        UnaryMathKind::Sign => Ok(quote!((#arg).signum())),
                        UnaryMathKind::Sqrt => Ok(quote!((#arg).sqrt())),
                        UnaryMathKind::Floor => Ok(quote!((#arg).floor())),
                        UnaryMathKind::Ceil => Ok(quote!((#arg).ceil())),
                    }
                }
                CallKind::BinaryMath { op } => {
                    let lhs = emit_value_expr(&call.args[0], spec, domain_key, env)?;
                    let rhs = emit_value_expr(&call.args[1], spec, domain_key, env)?;
                    match op {
                        BinaryMathKind::Pow => Ok(quote!((#lhs).powf(#rhs))),
                        BinaryMathKind::Min => Ok(quote!({
                            let lhs = #lhs;
                            let rhs = #rhs;
                            if lhs < rhs { lhs } else { rhs }
                        })),
                        BinaryMathKind::Max => Ok(quote!({
                            let lhs = #lhs;
                            let rhs = #rhs;
                            if lhs > rhs { lhs } else { rhs }
                        })),
                    }
                }
            }
        }
    }
}

fn emit_return_value(
    returns: &ReturnExpr,
    return_types: &[(Type, String)],
    domain_key: &str,
    env: &HashMap<String, TokenStream2>,
) -> syn::Result<TokenStream2> {
    let mut values = Vec::new();
    match returns {
        ReturnExpr::Single(expr) => {
            if return_types[0].1 == domain_key {
                values.push(emit_return_leaf(expr, env)?);
            }
        }
        ReturnExpr::Tuple(exprs) => {
            for (idx, expr) in exprs.iter().enumerate() {
                if return_types[idx].1 == domain_key {
                    values.push(emit_return_leaf(expr, env)?);
                }
            }
        }
    }
    Ok(aggregate_expr(values))
}

fn emit_return_leaf(
    expr: &ExprNode,
    env: &HashMap<String, TokenStream2>,
) -> syn::Result<TokenStream2> {
    match expr {
        ExprNode::Ref(ident) => env
            .get(&ident.to_string())
            .cloned()
            .ok_or_else(|| syn::Error::new(ident.span(), "missing exported value on this domain")),
        _ => Err(syn::Error::new(
            expr.span(),
            "complex tail expressions must be lowered into preceding let bindings",
        )),
    }
}

fn emit_input_unpack(input_streams: &[&StreamParam]) -> syn::Result<TokenStream2> {
    if input_streams.is_empty() {
        Ok(TokenStream2::new())
    } else if input_streams.len() == 1 {
        let name = internal_input_ident(input_streams[0], 0);
        let ty = &input_streams[0].value_ty;
        Ok(quote! { let #name: #ty = input; })
    } else {
        let names = input_streams
            .iter()
            .enumerate()
            .map(|(idx, stream)| internal_input_ident(stream, idx))
            .collect::<Vec<_>>();
        let types = input_streams
            .iter()
            .map(|stream| &stream.value_ty)
            .collect::<Vec<_>>();
        Ok(quote! { let (#(#names),*): (#(#types),*) = input; })
    }
}

fn internal_input_ident(stream: &StreamParam, stream_idx: usize) -> Ident {
    Ident::new(
        &format!("__cw_input_{}_{}", stream_idx, stream.name),
        Span::mixed_site(),
    )
}

fn internal_binding_ident(binding: &Binding, binding_idx: usize, output_idx: usize) -> Ident {
    let output_name = &binding.outputs[output_idx];
    Ident::new(
        &format!("__cw_binding_{}_{}_{}", binding_idx, output_idx, output_name),
        Span::mixed_site(),
    )
}

fn internal_temp_ident(binding_idx: usize, output_idx: usize, suffix: &str) -> Ident {
    Ident::new(
        &format!("__cw_binding_{}_{}_{}", binding_idx, output_idx, suffix),
        Span::mixed_site(),
    )
}

fn aggregate_type(types: Vec<Type>) -> TokenStream2 {
    match types.len() {
        0 => quote!(()),
        1 => {
            let ty = &types[0];
            quote!(#ty)
        }
        _ => quote!((#(#types),*)),
    }
}

fn aggregate_expr(values: Vec<TokenStream2>) -> TokenStream2 {
    match values.len() {
        0 => quote!(()),
        1 => {
            let value = &values[0];
            quote!(#value)
        }
        _ => quote!((#(#values),*)),
    }
}

fn ide_stream_ty_for_slot(
    spec: &ModuleSpec,
    slot: &OutputSlot,
    span: Span,
) -> syn::Result<TokenStream2> {
    let type_key = slot
        .type_key
        .as_ref()
        .ok_or_else(|| syn::Error::new(span, "missing IDE binding type"))?;
    let domain_key = slot
        .domain_key
        .as_ref()
        .ok_or_else(|| syn::Error::new(span, "missing IDE binding domain"))?;
    let value_ty = spec
        .types
        .get(type_key)
        .ok_or_else(|| syn::Error::new(span, "missing IDE binding type"))?;
    let domain_ty = spec
        .domains
        .get(domain_key)
        .ok_or_else(|| syn::Error::new(span, "missing IDE binding domain"))?;
    Ok(quote!(::chronoweave::Stream<#value_ty, #domain_ty>))
}
