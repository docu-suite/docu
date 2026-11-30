//! Parsing and deterministic emulation of VBA source modules.

pub mod ast;
pub mod diagnostic;
pub mod emulator;
mod emulator_support;
pub mod env;
pub mod expr;
pub mod host_action;
mod host_data;
pub mod identifiers;
pub mod lexer;
pub mod parser;
pub mod triage;

pub use ast::{Module, ModuleItem, Procedure, ProcedureKind, Statement, Visibility};
pub use diagnostic::{Diagnostic, Span, VbaError};
pub use emulator::{
    EmulationFlow, EmulationFlowKind, EmulationOptions, EmulationResult, HostData,
    ModuleRuntimeSource, TraceRecord, TraceStatus, emulate,
};
pub use env::{VbaEnvironment, VbaEnvironmentConfig};
pub use expr::{Expression, ExpressionArgument, ExpressionKind, LiteralKind, parse_expression};
pub use host_action::{
    HostActionBridge, HostActionCheckpoint, HostActionLocals, HostActionOutcome, HostActionValue,
    parse_host_number, render_host_bytes_literal,
};
pub use identifiers::{IdentifierInventory, identifier_inventory};
pub use lexer::{Keyword, Lexer, Token, TokenKind, lex};
pub use parser::{ParseOptions, parse_module};
