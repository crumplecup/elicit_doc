//! Synthetic rustdoc [`Crate`] values for collect regression tests.

use std::collections::HashMap;
use std::path::{Path as FsPath, PathBuf};
use tracing::instrument;

use rustdoc_types::{
    Abi, Crate, ExternalCrate, Function, FunctionHeader, FunctionSignature, GenericBound, Generics,
    Id, Item, ItemEnum, ItemKind, ItemSummary, Module, Path, Target, Type, Use, Visibility,
    WherePredicate,
};

use crate::error::ElicitDocResult;

/// Serialize a synthetic crate to JSON for [`crate::parse_rustdoc_json`] tests.
#[instrument(skip(path, krate))]
pub fn write_rustdoc_crate_json(path: &FsPath, krate: &Crate) -> ElicitDocResult<()> {
    let body = serde_json::to_string_pretty(krate)?;
    std::fs::write(path, body)?;
    Ok(())
}

#[instrument]
pub fn foreign_reexport_rustdoc_crate() -> Crate {
    let root_id = Id(1);
    let use_id = Id(10);
    let foreign_id = Id(20);

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some("reqwest".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![use_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        use_id,
        Item {
            id: use_id,
            crate_id: 0,
            name: None,
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Use(Use {
                source: "http::header::HeaderName".to_string(),
                name: "HeaderName".to_string(),
                id: Some(foreign_id),
                is_glob: false,
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["reqwest".to_string()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        use_id,
        ItemSummary {
            crate_id: 0,
            path: vec![
                "reqwest".to_string(),
                "header".to_string(),
                "HeaderName".to_string(),
            ],
            kind: ItemKind::Use,
        },
    );
    paths.insert(
        foreign_id,
        ItemSummary {
            crate_id: 1,
            path: vec![
                "http".to_string(),
                "header".to_string(),
                "HeaderName".to_string(),
            ],
            kind: ItemKind::Struct,
        },
    );

    let mut external_crates = HashMap::new();
    external_crates.insert(
        1,
        ExternalCrate {
            name: "http".to_string(),
            html_root_url: None,
            path: PathBuf::from("/tmp/http.rmeta"),
        },
    );

    Crate {
        root: root_id,
        crate_version: Some("1.0.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates,
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

#[instrument]
pub fn foreign_where_predicate_rustdoc_crate() -> Crate {
    let root_id = Id(1);
    let function_id = Id(10);
    let foreign_id = Id(20);

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some("reqwest".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![function_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        function_id,
        Item {
            id: function_id,
            crate_id: 0,
            name: Some("header".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Function(Function {
                sig: FunctionSignature {
                    inputs: vec![("self".to_string(), Type::Generic("Self".to_string()))],
                    output: None,
                    is_c_variadic: false,
                },
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: vec![WherePredicate::BoundPredicate {
                        type_: Type::ResolvedPath(Path {
                            path: "HeaderName".to_string(),
                            id: foreign_id,
                            args: None,
                        }),
                        bounds: vec![GenericBound::TraitBound {
                            trait_: Path {
                                path: "IntoHeaderName".to_string(),
                                id: Id(21),
                                args: None,
                            },
                            generic_params: Vec::new(),
                            modifier: rustdoc_types::TraitBoundModifier::None,
                        }],
                        generic_params: Vec::new(),
                    }],
                },
                header: FunctionHeader {
                    is_const: false,
                    is_unsafe: false,
                    is_async: false,
                    abi: Abi::Rust,
                },
                has_body: true,
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["reqwest".to_string()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        function_id,
        ItemSummary {
            crate_id: 0,
            path: vec![
                "reqwest".to_string(),
                "RequestBuilder".to_string(),
                "header".to_string(),
            ],
            kind: ItemKind::Function,
        },
    );
    paths.insert(
        foreign_id,
        ItemSummary {
            crate_id: 1,
            path: vec![
                "http".to_string(),
                "header".to_string(),
                "name".to_string(),
                "HeaderName".to_string(),
            ],
            kind: ItemKind::Struct,
        },
    );

    let mut external_crates = HashMap::new();
    external_crates.insert(
        1,
        ExternalCrate {
            name: "http".to_string(),
            html_root_url: None,
            path: PathBuf::from("/tmp/http.rmeta"),
        },
    );

    Crate {
        root: root_id,
        crate_version: Some("1.0.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates,
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

#[instrument]
pub fn same_crate_reexport_alias_rustdoc_crate() -> Crate {
    let root_id = Id(1);
    let internal_module_id = Id(2);
    let internal_client_id = Id(3);
    let reexport_id = Id(4);

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some("reqwest".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![reexport_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        internal_module_id,
        Item {
            id: internal_module_id,
            crate_id: 0,
            name: Some("async_impl".to_string()),
            span: None,
            visibility: Visibility::Default,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: false,
                items: vec![internal_client_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        internal_client_id,
        Item {
            id: internal_client_id,
            crate_id: 0,
            name: Some("Client".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Struct(rustdoc_types::Struct {
                kind: rustdoc_types::StructKind::Unit,
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                impls: Vec::new(),
            }),
        },
    );
    index.insert(
        reexport_id,
        Item {
            id: reexport_id,
            crate_id: 0,
            name: None,
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Use(Use {
                source: "reqwest::async_impl::client::Client".to_string(),
                name: "Client".to_string(),
                id: Some(internal_client_id),
                is_glob: false,
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["reqwest".to_string()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        internal_client_id,
        ItemSummary {
            crate_id: 0,
            path: vec![
                "reqwest".to_string(),
                "async_impl".to_string(),
                "client".to_string(),
                "Client".to_string(),
            ],
            kind: ItemKind::Struct,
        },
    );
    paths.insert(
        reexport_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["reqwest".to_string(), "Client".to_string()],
            kind: ItemKind::Use,
        },
    );

    Crate {
        root: root_id,
        crate_version: Some("1.0.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates: HashMap::new(),
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

#[instrument]
pub fn sealed_non_reachable_rustdoc_crate() -> Crate {
    let root_id = Id(1);
    let sealed_type_id = Id(2);

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some("reqwest".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![sealed_type_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        sealed_type_id,
        Item {
            id: sealed_type_id,
            crate_id: 0,
            name: Some("Conn".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Struct(rustdoc_types::Struct {
                kind: rustdoc_types::StructKind::Unit,
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                impls: Vec::new(),
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["reqwest".to_string()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        sealed_type_id,
        ItemSummary {
            crate_id: 0,
            path: vec![
                "reqwest".to_string(),
                "connect".to_string(),
                "sealed".to_string(),
                "Conn".to_string(),
            ],
            kind: ItemKind::Struct,
        },
    );

    Crate {
        root: root_id,
        crate_version: Some("1.0.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates: HashMap::new(),
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}

#[instrument]
pub fn trenchcoat_build_raw_rustdoc_crate() -> Crate {
    let root_id = Id(1);
    let wrapper_id = Id(2);
    let impl_id = Id(3);
    let build_raw_id = Id(4);
    let result_id = Id(5);
    let proxy_id = Id(6);

    let mut index = HashMap::new();
    index.insert(
        root_id,
        Item {
            id: root_id,
            crate_id: 0,
            name: Some("elicitation".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Module(Module {
                is_crate: true,
                items: vec![wrapper_id, impl_id],
                is_stripped: false,
            }),
        },
    );
    index.insert(
        wrapper_id,
        Item {
            id: wrapper_id,
            crate_id: 0,
            name: Some("ReqwestProxy".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Struct(rustdoc_types::Struct {
                kind: rustdoc_types::StructKind::Unit,
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                impls: vec![impl_id],
            }),
        },
    );
    index.insert(
        impl_id,
        Item {
            id: impl_id,
            crate_id: 0,
            name: None,
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Impl(rustdoc_types::Impl {
                is_unsafe: false,
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                provided_trait_methods: Vec::new(),
                trait_: None,
                for_: Type::ResolvedPath(Path {
                    path: "crate::ReqwestProxy".to_string(),
                    id: wrapper_id,
                    args: None,
                }),
                items: vec![build_raw_id],
                is_negative: false,
                is_synthetic: false,
                blanket_impl: None,
            }),
        },
    );
    index.insert(
        build_raw_id,
        Item {
            id: build_raw_id,
            crate_id: 0,
            name: Some("build_raw".to_string()),
            span: None,
            visibility: Visibility::Public,
            docs: None,
            links: HashMap::new(),
            attrs: Vec::new(),
            deprecation: None,
            inner: ItemEnum::Function(Function {
                sig: FunctionSignature {
                    inputs: vec![(
                        "self".to_string(),
                        Type::BorrowedRef {
                            lifetime: None,
                            is_mutable: false,
                            type_: Box::new(Type::Generic("Self".to_string())),
                        },
                    )],
                    output: Some(Type::ResolvedPath(Path {
                        path: "crate::ElicitResult".to_string(),
                        id: result_id,
                        args: Some(Box::new(rustdoc_types::GenericArgs::AngleBracketed {
                            args: vec![rustdoc_types::GenericArg::Type(Type::ResolvedPath(Path {
                                path: "reqwest::Proxy".to_string(),
                                id: proxy_id,
                                args: None,
                            }))],
                            constraints: Vec::new(),
                        })),
                    })),
                    is_c_variadic: false,
                },
                generics: Generics {
                    params: Vec::new(),
                    where_predicates: Vec::new(),
                },
                header: FunctionHeader {
                    is_const: false,
                    is_unsafe: false,
                    is_async: false,
                    abi: Abi::Rust,
                },
                has_body: true,
            }),
        },
    );

    let mut paths = HashMap::new();
    paths.insert(
        root_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["elicitation".to_string()],
            kind: ItemKind::Module,
        },
    );
    paths.insert(
        wrapper_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["elicitation".to_string(), "ReqwestProxy".to_string()],
            kind: ItemKind::Struct,
        },
    );
    paths.insert(
        result_id,
        ItemSummary {
            crate_id: 0,
            path: vec!["elicitation".to_string(), "ElicitResult".to_string()],
            kind: ItemKind::TypeAlias,
        },
    );
    paths.insert(
        proxy_id,
        ItemSummary {
            crate_id: 1,
            path: vec!["reqwest".to_string(), "Proxy".to_string()],
            kind: ItemKind::Struct,
        },
    );

    let mut external_crates = HashMap::new();
    external_crates.insert(
        1,
        ExternalCrate {
            name: "reqwest".to_string(),
            html_root_url: None,
            path: PathBuf::from("/tmp/reqwest.rmeta"),
        },
    );

    Crate {
        root: root_id,
        crate_version: Some("1.0.0".to_string()),
        includes_private: false,
        index,
        paths,
        external_crates,
        target: Target {
            triple: "x86_64-unknown-linux-gnu".to_string(),
            target_features: Vec::new(),
        },
        format_version: rustdoc_types::FORMAT_VERSION,
    }
}
