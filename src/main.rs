/*
 *  415 Final Project - Math Parser
 *  Author: Hamilton Ferris
 *  Description: Parses stdin into some mathematical expression using
 *  Abstract Syntax Trees (AST) and solves.
 */

use std::io;

const Tok_Max: i32 = 1024;

#[derive(Default, Debug)]
enum TOKENTYPE {
	TOKNUM,
	TOKPLUS,
	TOKMINUS,
	TOKMULT,
	TOKDIV,
	TOKLPAREN,
	TOKRPAREN,

	// extended tokens for power, root, factorial, and logarithm.
	TOKPOW,
	TOKFACT,
	TOKROOT,
	TOKLOG,
	#[default]
	TOKEND,
}


// a node can be either a number or operation
#[derive(Default, Debug)]
enum NODETYPE {
	NODENUM,
	NODEOP,
	// used for initializing
	#[default]
	NODEDEF
}

#[derive(Default, Debug, Clone)]
struct Token {
	tok_type: TOKENTYPE,
	value: f64,
}

#[derive(Default)]
struct AST {
	node_type: NODETYPE,
	value: f64,
	op: TOKENTYPE,
	left: *mut AST,
	right: *mut AST,
}

impl AST {
	fn make_num(val: i32) -> Box<Self> {
		Box::new(Self {
			node_type: NODETYPE::NODENUM,
			value: val,
			op: TOKENTYPE::TOK_NUM,
			left: None,
			right: None,
		})
	}
	fn make_binop(op: TOKENTYPE, left: *AST, right: *AST) -> Box<Self> {
		Box::new(Self {
			node_type: NODETYPE::NODEOP,
			value: 0,
			op: op,
			left: left,
			right: right,
		})
	}
}

static mut pos: i32 = 0;

fn main() -> io::Result<()> {
	let mut buffer = String::new();
	println!("Type 'exit' to exit the program.");

	println!("{:?}", tokens);
	while buffer.trim() != "exit" {
		buffer = String::new();
		io::stdin().read_line(&mut buffer)?;
		let tokens: Token = tokenize(buffer);
	}
	Ok(())
}

fn tokenize(input: String) -> Token {
	let toks = vec![Token::default(); Tok_Max];
	// i is input index, t is token index
	let (i: i32, t: i32) = (0, 0);
	while (input[i] != '\0' && input[i] != '\n') {
		let input[i]: char = input[i]
		if (input[i].is_whitespace()) {
			i++;
			continue;
		}
		if (input[i].is_ascii_digit()) {
			let val: i32 = 0;
			while (input[i].is_ascii_digit()) {
				val = val * 10 + (input[i] - '0');
				i++;
			}
			toks[t++] = Token::new(TOK_NUM, val);
			continue;
		}
		match (input[i]) {
			'+' => toks[t++] = Token::new(TOKPLUS, 0),
			'-' => toks[t++] = Token::new(TOKMINUS, 0),
			'*' => toks[t++] = Token::new(TOKMULT, 0),
			'/' => toks[t++] = Token::new(TOKDIV, 0),
			'(' => toks[t++] = Token::new(TOKLPAREN, 0),
			')' => toks[t++] = Token::new(TOKRPAREN, 0),
			_ => printf("Unkown character {}", input[i]);
		}
		i++
	}
	toks[t++] = Token::new(TOKEND, 0);
	return toks;
}
