use logos::Logos;

#[derive(Logos, Debug, Clone, PartialEq, Eq, Hash)]
#[logos(export_dir = "logos_dbg")]
pub enum Token<'src> {
	#[regex(r"(_|\p{XID_Start}|\p{Extended_Pictographic})([\u{200D}]|\p{XID_Continue}|\p{Extended_Pictographic})*")]
	Ident(&'src str),
	#[token("if")]
	If,
	#[token("else")]
	Else,
	#[token("let")]
	Let,
	#[token("fn")]
	Fn,
	#[token("return")]
	Return,
	#[token("(")]
	ParenOpen,
	#[token(")")]
	ParenClose,
	#[regex("\".*?\"")]
	StringLiteral(&'src str),
	#[token(";")]
	Semicolon,
	#[regex(r"\p{Pat_WS}&&[^\n\r\u2028\u2029]")]
	Whitespace,
	#[regex(r"(\r\n|\n|\r|\u2028|\u2029)")]
	Newline,
}

#[cfg(test)]
mod tests {
	use super::*;
	use std::assert_matches;

	#[test]
	fn lex_hello_world() {
		const SCRIPT: &str = "println(\"Hello, World!\");";

		let mut lexer = Token::lexer(SCRIPT);

		assert_eq!(lexer.next(), Some(Ok(Token::Ident("println"))));
		assert_eq!(lexer.next(), Some(Ok(Token::ParenOpen)));
		assert_eq!(
			lexer.next(),
			Some(Ok(Token::StringLiteral("\"Hello, World!\"")))
		);
		assert_eq!(lexer.next(), Some(Ok(Token::ParenClose)));
		assert_eq!(lexer.next(), Some(Ok(Token::Semicolon)));
		assert_eq!(lexer.next(), None);
	}

	#[test]
	fn valid_idents_lex() {
		const SCRIPT: &str = "
x
foo
bar_baz
_starts_with_underscore
has1number
日本語
français
русский
العربية
中文识别
x_日本語_mixed_123
🎉
😄🤹
👨‍👩‍👧‍👦
💻_variable_name
test_🔥_suffix
";

		let lexer = Token::lexer(SCRIPT).spanned();

		for (token, span) in lexer {
			if let Err(()) = token {
				let src = &SCRIPT[span.clone()];
				eprintln!("ERROR: {span:?}: {src} ({})", src.escape_unicode());
			}
			assert_matches!(token, Ok(Token::Ident(_)) | Ok(Token::Newline));
		}

		// // Explicit Fitzpatrick skin tone modifier test (U+1F3FD = type 4)
		// let result = Token::lexer("👋\u{1f3fd}").next();
		// assert_eq!(
		// 	result,
		// 	Some(Ok(Token::Ident("👋\u{1f3fd}"))),
		// 	"Fitzpatrick modifier (U+1F3FD) should be part of Ident"
		// );

		// // Regional indicators for flag emojis
		// let flag_result = Token::lexer("\u{1f1fa}\u{1f1f8}").next();
		// assert_eq!(flag_result, Some(Ok(Token::Ident("🇺🇸"))));
	}
}
