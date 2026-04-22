/*
 *  415 Final Project - Math Parser
 *  Author: Hamilton Ferris
 *  Date: 04/21/26
 *  Description: Parses stdin into some mathematical expression using
 *  Abstract Syntax Trees (AST) and solves.
 */

use std::io;

#[derive(Debug)]
enum UnaryOpKind {
        Sqrt, // sqrt op is &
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

#[derive(Default, Debug)]
enum TOKENTYPE {
	TOKNUM,
	TOKPLUS,
	TOKMINUS,
	TOKMULT,
	TOKDIV,
	TOKLPAREN,
	TOKRPAREN,

	// extended tokens for power, root, and factorial
	TOKPOW,
	TOKFACT,
	TOKROOT,
	TOKLOG,
	#[default]
	TOKEND,
}

#[derive(Default, Debug)]
struct Token {
	tok_type: TOKENTYPE,
	value: f64,
}

fn tokenize(input: String) -> Vec<Token> {
        let mut tok_vec: Vec<Token> = vec![];
        for c in input.split_whitespace() {
                match c.parse() {
                        Ok(val) => { 
                                println!("{}", val);
                                tok_vec.push(Token{tok_type: TOKENTYPE::TOKNUM, value: val}); },
                        Err(_) => continue,
                }
                
        }
        tok_vec
}

fn main() {
        println!("{:?}", tokenize("1 + 2 * 3".to_string()));
}
