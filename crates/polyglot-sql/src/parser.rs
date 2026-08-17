use crate::error::Result;
use crate::expressions::*;
use crate::guard::{
    ComplexityGuardOptions, TokenGuardStats,
};
use crate::tokens::ParserToken;
use std::sync::Arc;

pub struct Parser {
    tokens: Vec<ParserToken>,
    current: usize,
    config: ParserConfig,
    /// Original source SQL (used for preserving exact text in Command expressions)
    source: Option<Arc<str>>,
    pending_leading_comments: Vec<String>,
    /// Whether token-level complexity guards have been applied to this token stream.
    guards_checked: bool,
    /// Token statistics collected during the internal zero-copy tokenization path.
    token_guard_stats: Option<TokenGuardStats>,
}

#[derive(Debug, Clone, Default)]
pub struct ParserConfig {
    /// Allow trailing commas in SELECT lists (e.g. BigQuery permits `SELECT a, b, FROM t`).
    pub allow_trailing_commas: bool,
    /// Dialect type for dialect-specific parsing behavior.
    pub dialect: Option<crate::dialects::DialectType>,
    /// Complexity guards for recursion-heavy parse paths.
    pub complexity_guard: ComplexityGuardOptions,
}

impl Parser {
    pub(crate) fn with_parser_tokens(
        tokens: Vec<ParserToken>,
        token_guard_stats: TokenGuardStats,
        config: ParserConfig,
        source: Arc<str>,
    ) -> Self {
        Self {
            tokens,
            current: 0,
            config,
            source: Some(source),
            pending_leading_comments: Vec::new(),
            guards_checked: false,
            token_guard_stats: Some(token_guard_stats),
        }
    }
    pub fn parse(&mut self) -> Result<Vec<Expression>> {
        todo!()
    }

    pub fn parse_standalone_data_type(&mut self) -> Result<DataType> {
        todo!()
    }
}
