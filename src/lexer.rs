use crate::{CompilerMessage, Span};
use crate::token::Token;

/// Lexer for Helion source code
pub struct Lexer<'a> {
    source: &'a str,
    position: usize,
    line: usize,
    column: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a str) -> Self {
        Self {
            source,
            position: 0,
            line: 1,
            column: 1,
        }
    }

    pub fn lex(&mut self) -> Result<Vec<(Token, Span)>, Vec<CompilerMessage>> {
        let mut tokens = Vec::new();
        let mut errors = Vec::new();

        while !self.is_at_end() {
            let start_pos = self.position;
            let start_line = self.line;
            let start_col = self.column;

            let token = self.next_token(&mut errors);
            let span = Span::new(start_pos, self.position, start_line, start_col);
            tokens.push((token, span));
        }

        // Add EOF token
        tokens.push((Token::Eof, Span::new(self.position, self.position, self.line, self.column)));

        if errors.is_empty() {
            Ok(tokens)
        } else {
            Err(errors)
        }
    }

    fn next_token(&mut self, errors: &mut Vec<CompilerMessage>) -> Token {
        self.skip_whitespace();

        if self.is_at_end() {
            return Token::Eof;
        }

        let c = self.advance();

        match c {
            // Single-character tokens
            '+' => Token::Plus,
            '-' => {
                if self.match_char('>') {
                    Token::Arrow
                } else {
                    Token::Minus
                }
            }
            '*' => Token::Star,
            '/' => {
                if self.match_char('/') {
                    self.read_comment()
                } else {
                    Token::Slash
                }
            }
            '%' => Token::Percent,
            '(' => Token::LParen,
            ')' => Token::RParen,
            '{' => Token::LBrace,
            '}' => Token::RBrace,
            '[' => Token::LBracket,
            ']' => Token::RBracket,
            ',' => Token::Comma,
            ';' => Token::Semicolon,
            ':' => {
                if self.match_char(':') {
                    Token::DoubleColon
                } else {
                    Token::Colon
                }
            }
            '.' => Token::Dot,
            '?' => Token::Question,
            '_' => Token::Underscore,
            '@' => Token::At,
            '#' => Token::Hash,
            '$' => Token::Dollar,
            '^' => Token::Caret,
            '!' => {
                if self.match_char('=') {
                    Token::NotEqual
                } else {
                    Token::Bang
                }
            }
            '=' => {
                if self.match_char('>') {
                    Token::FatArrow
                } else if self.match_char('=') {
                    Token::Equal
                } else {
                    Token::Assign
                }
            }
            '<' => {
                if self.match_char('=') {
                    Token::LessEqual
                } else {
                    Token::Less
                }
            }
            '>' => {
                if self.match_char('=') {
                    Token::GreaterEqual
                } else {
                    Token::Greater
                }
            }
            '&' => {
                if self.match_char('&') {
                    Token::And
                } else {
                    Token::Ref
                }
            }
            '|' => {
                if self.match_char('|') {
                    Token::Or
                } else {
                    // Single pipe - not a token yet
                    errors.push(CompilerMessage::Error {
                        span: self.current_span(),
                        message: format!("Unexpected character: '{}'", c),
                    });
                    Token::Eof
                }
            }
            '"' => self.read_string(),
            '\n' => {
                self.line += 1;
                self.column = 1;
                Token::Newline
            }
            c if c.is_ascii_digit() => self.read_number(c),
            c if c.is_alphabetic() || c == '_' => self.read_identifier(c),
            _ => {
                errors.push(CompilerMessage::Error {
                    span: self.current_span(),
                    message: format!("Unexpected character: '{}'", c),
                });
                Token::Eof
            }
        }
    }

    fn read_comment(&mut self) -> Token {
        let start = self.position;
        while !self.is_at_end() && self.peek() != '\n' {
            self.advance();
        }
        Token::Comment(self.source[start..self.position].to_string())
    }

    fn read_string(&mut self) -> Token {
        let mut result = String::new();
        while !self.is_at_end() && self.peek() != '"' {
            if self.peek() == '\\' {
                self.advance();
                match self.advance() {
                    'n' => result.push('\n'),
                    't' => result.push('\t'),
                    'r' => result.push('\r'),
                    '\\' => result.push('\\'),
                    '"' => result.push('"'),
                    c => result.push(c),
                }
            } else {
                result.push(self.advance());
            }
        }
        if !self.is_at_end() {
            self.advance(); // consume closing "
        }
        Token::String(result)
    }

    fn read_number(&mut self, first: char) -> Token {
        let mut result = first.to_string();
        let mut is_float = false;

        while !self.is_at_end() && (self.peek().is_ascii_digit() || self.peek() == '.') {
            if self.peek() == '.' {
                is_float = true;
            }
            result.push(self.advance());
        }

        if is_float {
            Token::Float(result.parse().unwrap_or(0.0))
        } else {
            Token::Int(result.parse().unwrap_or(0))
        }
    }

    fn read_identifier(&mut self, first: char) -> Token {
        let mut result = first.to_string();
        while !self.is_at_end() && (self.peek().is_alphanumeric() || self.peek() == '_') {
            result.push(self.advance());
        }

        // Check for keywords
        match result.as_str() {
            "fn" => Token::Fn,
            "return" => Token::Return,
            "if" => Token::If,
            "else" => Token::Else,
            "match" => Token::Match,
            "loop" => Token::Loop,
            "while" => Token::While,
            "for" => Token::For,
            "in" => Token::In,
            "break" => Token::Break,
            "continue" => Token::Continue,
            "yield" => Token::Yield,
            "struct" => Token::Struct,
            "enum" => Token::Enum,
            "trait" => Token::Trait,
            "impl" => Token::Impl,
            "type" => Token::Type,
            "where" => Token::Where,
            "const" => Token::Const,
            "mut" => Token::Mut,
            "ref" => Token::Ref,
            "let" => Token::Let,
            "var" => Token::Var,
            "move" => Token::Move,
            "borrow" => Token::Borrow,
            "owned" => Token::Owned,
            "shared" => Token::Shared,
            "unique" => Token::Unique,
            "linear" => Token::Linear,
            "affine" => Token::Affine,
            "region" => Token::Region,
            "arena" => Token::Arena,
            "effect" => Token::Effect,
            "handle" => Token::Handle,
            "perform" => Token::Perform,
            "resume" => Token::Resume,
            "cap" => Token::Cap,
            "capability" => Token::Capability,
            "requires" => Token::Requires,
            "intent" => Token::Intent,
            "by" => Token::By,
            "with" => Token::With,
            "model" => Token::Model,
            "semantic" => Token::Semantic,
            "embed" => Token::Embed,
            "generate" => Token::Generate,
            "verify" => Token::Verify,
            "async" => Token::Async,
            "await" => Token::Await,
            "spawn" => Token::Spawn,
            "send" => Token::Send,
            "recv" => Token::Recv,
            "par" => Token::Par,
            "distributed" => Token::Distributed,
            "node" => Token::Node,
            "actor" => Token::Actor,
            "process" => Token::Process,
            "module" => Token::Module,
            "import" => Token::Import,
            "export" => Token::Export,
            "as" => Token::As,
            "pub" => Token::Pub,
            "private" => Token::Private,
            "internal" => Token::Internal,
            "package" => Token::Package,
            "unsafe" => Token::Unsafe,
            "verified" => Token::Verified,
            "ghost" => Token::Ghost,
            "proof" => Token::Proof,
            "invariant" => Token::Invariant,
            "preconditions" => Token::Preconditions,
            "postconditions" => Token::Postconditions,
            "assert" => Token::Assert,
            "assume" => Token::Assume,
            "trusted" => Token::Trusted,
            "live" => Token::Live,
            "hot" => Token::Hot,
            "trace" => Token::Trace,
            "rewind" => Token::Rewind,
            "snapshot" => Token::Snapshot,
            "reactive" => Token::Reactive,
            "stream" => Token::Stream,
            "signal" => Token::Signal,
            "state" => Token::State,
            "true" => Token::Bool(true),
            "false" => Token::Bool(false),
            "()" => Token::Unit,
            _ => Token::Ident(result),
        }
    }

    fn skip_whitespace(&mut self) {
        while !self.is_at_end() {
            match self.peek() {
                ' ' | '\t' | '\r' => {
                    self.advance();
                }
                _ => break,
            }
        }
    }

    fn advance(&mut self) -> char {
        let c = self.source.chars().nth(self.position).unwrap_or('\0');
        self.position += 1;
        self.column += 1;
        c
    }

    fn peek(&self) -> char {
        self.source.chars().nth(self.position).unwrap_or('\0')
    }

    fn match_char(&mut self, expected: char) -> bool {
        if self.is_at_end() || self.peek() != expected {
            false
        } else {
            self.advance();
            true
        }
    }

    fn is_at_end(&self) -> bool {
        self.position >= self.source.len()
    }

    fn current_span(&self) -> Span {
        Span::new(self.position, self.position, self.line, self.column)
    }
}

/// Public lexing function
pub fn lex(source: &str, messages: &mut Vec<CompilerMessage>) -> Result<Vec<(Token, Span)>, Vec<CompilerMessage>> {
    let mut lexer = Lexer::new(source);
    lexer.lex()
}
