/*
 *  415 Final Project - Math Parser
 *  Author: Hamilton Ferris *  Date: 04/21/26
 *  Description: Parses stdin into some mathematical expression using
 *  Abstract Syntax Trees (AST) and solves.
 */

use std::io;

#[derive(Debug)]
enum UnaryOpKind {
        Fact // 5!
}

#[derive(Debug)]
enum BinaryOpKind {
        Add,
        Sub,
        Div,
        Mul,
        Pow,
        Mod
}

#[derive(Debug)]
enum AST {
        UnOp {
                kind: UnaryOpKind,
                val: Box<AST>
        },
        BinOp {
                kind: BinaryOpKind,
                left: Box<AST>,
                right: Box<AST>
        },
        Num(f64)
}

impl AST {
        fn make_num(val: f64) -> Self {
                AST::Num(val)
        }
        fn make_binop(op: BinaryOpKind, left: Box<AST>, right: Box<AST>) -> Self {
                AST::BinOp{kind: op, left: left, right: right}
        }
        fn make_unop(op: UnaryOpKind, val: Box<AST>) -> Self {
                AST::UnOp{kind: op, val: val}
        }
}

#[derive(Debug, Clone)]
enum TokenType {
	Num(f64),
	Plus,
	Minus,
	Mult,
	Div,
	LParen,
	RParen,
	// extended tokens for power, modulo, and factorial
	Pow,
        Mod,
	Fact,
	End,
}

#[derive(Debug)]
struct Token {
	tok_type: TokenType,
}

struct Parser {
        tokens: Vec<Token>,
        pos: usize,
}

impl Parser {
        fn new(tokens: Vec<Token>) -> Self {
                Self { tokens, pos: 0 }
        }
        fn current(&self) -> &TokenType {
                if self.pos >= self.tokens.len() {
                        &TokenType::End
                } else {
                        &self.tokens[self.pos].tok_type
                }
        }
        fn eat(&mut self, tok: &TokenType) {
                if std::mem::discriminant(self.current()) == std::mem::discriminant(tok) {
                        self.pos += 1;
                } else {
                        panic!("Unexpected token {:?} at position {:?}, expected {:?}", self.current(), self.pos, tok);
                }
        }
        fn advance(&mut self) -> TokenType {
                let tok = self.current().clone();
                self.pos += 1;
                tok
        }
        // parser trees ordered in precedence order
        /*      expr   -> term (+/-)
                term   -> power (*, /, %)
                power  -> factor (^)
                factor -> init (!)
                init   -> numbers, parentheses
        */

        // initial chars like 1..n and ().
        fn parse_init(&mut self) -> AST {
                match self.advance() {
                        // if num, parse number
                        TokenType::Num(n) => {
                                AST::make_num(n)
                        }
                        //elif L parenthesis, parse until R parenthesis
                        TokenType::LParen => {
                                self.eat(&TokenType::LParen);
                                let node = self.parse_expr();
                                node
                        }
                        _ => panic!("Invalid {:?}", self.current()),
                }
        }


        fn parse_factor(&mut self) -> AST {
                let mut node = self.parse_init();

                while matches!(self.current(), TokenType::Fact) {
                        self.eat(&TokenType::Fact);
                        node = AST::make_unop(UnaryOpKind::Fact, Box::new(node));
                }

                node
        }

        fn parse_expr(&mut self) -> AST {
                let mut node = self.parse_term();

                loop {
                        match self.current() {
                                TokenType::Plus => {
                                        self.eat(&TokenType::Plus);
                                        let right = self.parse_term();
                                        node = AST::make_binop(BinaryOpKind::Add, Box::new(node), Box::new(right));
                                }
                                TokenType::Minus => {
                                        self.eat(&TokenType::Minus);
                                        let right = self.parse_term();
                                        node = AST::make_binop(BinaryOpKind::Sub, Box::new(node), Box::new(right));
                                }
                                _ => break,
                        }
                }

                node
        }
        fn parse_term(&mut self) -> AST {
                let mut node = self.parse_power();

                loop {
                        match self.current() {
                                TokenType::Mult => {
                                        self.eat(&TokenType::Mult);
                                        let right = self.parse_power();
                                        node = AST::make_binop(BinaryOpKind::Mul, Box::new(node), Box::new(right));
                                }
                                TokenType::Div => {
                                        self.eat(&TokenType::Div);
                                        let right = self.parse_power();
                                        node = AST::make_binop(BinaryOpKind::Div, Box::new(node), Box::new(right));
                                }
                                TokenType::Mod => {
                                        self.eat(&TokenType::Mod);
                                        let right = self.parse_power();
                                        node = AST::make_binop(BinaryOpKind::Mod, Box::new(node), Box::new(right));
                                }
                                _ => break,
                        }
                }

                node
        }

        fn parse_power(&mut self) -> AST {
                let mut node = self.parse_factor();

                if matches!(self.current(), TokenType::Pow) {
                        self.eat(&TokenType::Pow);
                        let right = self.parse_power(); // right associative
                        node = AST::make_binop(BinaryOpKind::Pow, Box::new(node), Box::new(right));
                }

                node
        }

}

fn tokenize(input: &str) -> Vec<Token> {
        let mut tokens = Vec::new();
        let mut chars = input.chars().peekable();

        while let Some(ch) = chars.next() {
                match ch {
                        c if c.is_ascii_whitespace() => continue,

                          c if c.is_ascii_digit() || c == '.' => {
                                  let mut s = String::new();
                                  s.push(c);
                                  while let Some(&nc) = chars.peek() {
                                          if nc.is_ascii_digit() || nc == '.' {
                                                  s.push(nc);
                                                  chars.next();
                                          } else {
                                                  break;
                                          }
                                  }
                                  let num: f64 = s.parse().expect("invalid number");
                                  tokens.push(Token { tok_type: TokenType::Num(num) });
                          }

                        '+' => tokens.push(Token { tok_type: TokenType::Plus }),
                                '-' => tokens.push(Token { tok_type: TokenType::Minus }),
                                '*' => tokens.push(Token { tok_type: TokenType::Mult }),
                                '/' => tokens.push(Token { tok_type: TokenType::Div }),
                                '(' => tokens.push(Token { tok_type: TokenType::LParen }),
                                ')' => tokens.push(Token { tok_type: TokenType::RParen }),
                                '^' => tokens.push(Token { tok_type: TokenType::Pow }),
                                '%' => tokens.push(Token { tok_type: TokenType::Mod }),
                                '!' => tokens.push(Token { tok_type: TokenType::Fact }),

                                other => panic!("Unknown character: {}", other),
                }
        }

        tokens.push(Token { tok_type: TokenType::End });
        tokens
}

fn eval(ast: AST) -> f64 {
        match ast {
                AST::Num(n) => n,
                AST::UnOp { kind, val } => match kind {
                        UnaryOpKind::Fact => {
                                let n = eval(*val);
                                (1..=n as u64).product::<u64>() as f64
                        }
                },
                AST::BinOp { kind, left, right } => {
                        let l = eval(*left);
                        let r = eval(*right);
                        match kind {
                                BinaryOpKind::Add => l + r,
                                BinaryOpKind::Sub => l - r,
                                BinaryOpKind::Mul => l * r,
                                BinaryOpKind::Div => l / r,
                                BinaryOpKind::Pow => l.powf(r),
                                BinaryOpKind::Mod => l % r,
                        }
                }
        }
}

fn main() {
        println!("Enter expression: Valid operators are: `+`, `-`, `*`, `/`, `!`, `%`, and `^`");
        
        loop {
                let mut input = String::new();
                if io::stdin().read_line(&mut input).is_err() {
                        break;
                }
                let tokens = tokenize(&input);
                let mut parser = Parser::new(tokens);
                let ast = parser.parse_expr();
                let result = eval(ast);
                println!("{}", result);
        }
}
