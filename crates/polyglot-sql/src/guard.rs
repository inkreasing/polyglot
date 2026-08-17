//! Shared complexity guards for recursion-heavy SQL operations.

use crate::error::{Error, Result};
use crate::expressions::Expression;
use crate::tokens::{ParserToken, Span, Token, TokenType};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ComplexityGuardOptions {
    /// Maximum allowed SQL input size in bytes.
    /// `None` disables this check.
    pub max_input_bytes: Option<usize>,
    /// Maximum allowed number of tokens after tokenization.
    /// `None` disables this check.
    pub max_tokens: Option<usize>,
    /// Maximum allowed AST node count after parsing.
    /// `None` disables this check.
    pub max_ast_nodes: Option<usize>,
    /// Maximum allowed AST depth after parsing.
    /// `None` disables this check.
    pub max_ast_depth: Option<usize>,
    /// Maximum allowed nested parenthesis depth before parsing.
    /// `None` disables this check.
    pub max_parenthesis_depth: Option<usize>,
    /// Maximum allowed nested function-call depth before parsing.
    /// `None` disables this check.
    pub max_function_call_depth: Option<usize>,
}

#[derive(Debug, Default)]
pub(crate) struct TokenGuardStats {
    pub token_count: usize,
    parenthesis_depth_spans: Vec<Span>,
    function_depth_spans: Vec<Span>,
    parenthesis_stack: Vec<bool>,
    parenthesis_depth: usize,
    function_depth: usize,
    previous_significant: Option<TokenType>,
}

impl TokenGuardStats {
    pub(crate) fn observe(&mut self, token_type: TokenType, span: Span) {
    }
}

impl Default for ComplexityGuardOptions {
    fn default() -> Self {
        Self {
            max_input_bytes: None,
            max_tokens: None,
            max_ast_nodes: None,
            max_ast_depth: None,
            max_parenthesis_depth: None,
            max_function_call_depth: None,
        }
    }
}

/// Enforce raw SQL input limits before tokenization.
pub fn enforce_input(sql: &str, options: &ComplexityGuardOptions) -> Result<()> {
    Ok(())
}

pub fn enforce_tokens(tokens: &[Token], options: &ComplexityGuardOptions) -> Result<()> {
    Ok(())
}

pub(crate) fn enforce_parser_tokens(
    tokens: &[ParserToken],
    options: &ComplexityGuardOptions,
) -> Result<()> {
    Ok(())
}

pub(crate) fn enforce_parser_token_stats(
    tokens: &[ParserToken],
    stats: &TokenGuardStats,
    options: &ComplexityGuardOptions,
) -> Result<()> {
    Ok(())
}


pub fn enforce_ast(expressions: &[Expression], options: &ComplexityGuardOptions) -> Result<()> {
    Ok(())
}

pub fn enforce_generate_ast(
    expression: &Expression,
    options: &ComplexityGuardOptions,
) -> Result<()> {
    Ok(())
}
