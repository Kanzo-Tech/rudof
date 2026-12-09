use std::fmt::{Display, Formatter};

/// Choice of RDF data backend for [`LoadDataBuilder`](crate::api::data::builders::LoadDataBuilder).
///
/// One source of truth shared between the lib and the CLI: every subcommand
/// that loads RDF data converts its `--backend` flag into a `BackendSpec`
/// before handing it to the builder.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum BackendSpec {
    /// Default: parse RDF into an in-process `OxigraphInMemory` graph.
    #[default]
    Memory,
    /// Send queries to a remote SPARQL endpoint (URL or a config-registered name).
    Endpoint(String),
}

impl Display for BackendSpec {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            BackendSpec::Memory => write!(f, "memory"),
            BackendSpec::Endpoint(s) => write!(f, "endpoint={s}"),
        }
    }
}

impl BackendSpec {
    /// `Some(url_or_name)` when an endpoint was requested.
    pub fn endpoint(&self) -> Option<&str> {
        match self {
            BackendSpec::Endpoint(s) => Some(s.as_str()),
            _ => None,
        }
    }
}
