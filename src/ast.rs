pub struct Ast {}

pub enum Token<'src> {
	Expr(Expr<'src>),
}

pub enum Lit<'src> {
	Bool(bool),
	U8(u8),
	U16(u16),
	U32(u32),
	U64(u64),
	U128(u128),
	I8(i8),
	I16(i16),
	I32(i32),
	I64(i64),
	I128(i128),
	F32(f32),
	F64(f64),
	Char(char),
	Str(&'src str),
	Unit, // ()
}

pub enum Expr<'src> {
	// Literals
	Lit(Lit<'src>),
	// Identifiers
	Ident(&'src str),
	// Binary operations
	BinOp(Box<Expr<'src>>, BinOp, Box<Expr<'src>>),
	// Unary operations
	UnOp(UnOp, Box<Expr<'src>>),
	// Function calls
	Call(Box<Expr<'src>>, Vec<Expr<'src>>),
	// Structs
	Struct(&'src str, Vec<Expr<'src>>),
	// Array
	Array(Vec<Expr<'src>>),
	// Tuple
	Tuple(Vec<Expr<'src>>),
	// Block
	Block(Vec<Expr<'src>>),
	// If
	If(Box<Expr<'src>>, Box<Expr<'src>>, Option<Box<Expr<'src>>>),
	// Match
	Match(Box<Expr<'src>>, Vec<MatchArm<'src>>),
	// For
	For(&'src str, Box<Expr<'src>>, Box<Expr<'src>>),
	// While
	While(Box<Expr<'src>>, Box<Expr<'src>>),
	// Loop
	Loop(Box<Expr<'src>>),
	// Break
	Break,
	// Continue
	Continue,
	// Return
	Return(Option<Box<Expr<'src>>>),
}

pub struct MatchArm<'src> {
	pattern: Pattern<'src>,
	guard: Option<Box<Expr<'src>>>,
	body: Box<Expr<'src>>,
}

pub enum Pattern<'src> {
	// Literals
	Lit(Lit<'src>),
	// Identifiers
	Ident(&'src str),
	// Wildcard
	Wildcard,
	// Structs
	Struct(&'src str, Vec<Pattern<'src>>),
	// Array
	Array(Vec<Pattern<'src>>),
	// Tuple
	Tuple(Vec<Pattern<'src>>),
	// Or
	Or(Vec<Pattern<'src>>),
}

pub enum BinOp {
	// Arithmetic
	Add,
	Sub,
	Mul,
	Div,
	Rem,
	Pow,
	// Bitwise
	BitAnd,
	BitOr,
	BitXor,
	Shl,
	Shr,
	// Comparison
	Eq,
	Ne,
	Lt,
	Le,
	Gt,
	Ge,
	// Logical
	And,
	Or,
	// Assignment
	Assign,
}

pub enum UnOp {
	Neg, // -x: arithmetic negation or bitwise NOT for integers and floats
	Deref, // *x: dereference a pointer (requires lifetime constraints)
	Not, // !x: logical negation or bitwise NOT for booleans/integers/floats
}

impl<'src> Token<'src> {
	pub fn parse(input: &'src str) -> Result<Self, ParseError> {
		let mut pos = 0;

		while pos < input.len() {
			match input.as_bytes()[pos] {
				b' ' | b'\t' | b'\n' => pos += 1, // Skip whitespace
				b'"' => return Ok(Token::Expr(Expr::Lit(Lit::Str(&input[pos..find(|c| c == '"').unwrap_or(input.len()))])),
				_ if input.as_bytes()[pos].is_ascii_alphabetic() || input.as_bytes()[pos] == b'_'=> {
					let end = input.find(|c: char| !c.is_alphanumeric() && c != '_').map_or(pos + 1, |i| i);
					return Ok(Token::Expr(Expr::Ident(&input[pos..end])));
				}
				b'+' => pos += 1, // Skip operator (simplified for demo)
				b'*' => pos += 1, // Skip operator (simplified for demo)
				_ => return Err(ParseError), // Unknown character
			}
		}

		Ok(Token::Expr(Expr::Lit(Lit::Unit))) // Default to unit if nothing found
	}
}

pub struct ParseError;

impl std::fmt::Display for ParseError {
	fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(f, "Parse error")
	}
}
