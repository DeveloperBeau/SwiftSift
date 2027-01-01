# Lexer

Lexer depends only on [Entities](Entities.md). It scans a UTF-8 buffer without allocating a copy of the text. It returns contiguous token spans. Each span uses the original byte offsets. An error discards the partial stream.

1. Classify the leading scalar using the [Swift lexical grammar](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/lexicalstructure/). Group identifiers, operators, numeric literals and whitespace. Keep the leading byte order mark separate.
2. Treat `#!` on the first line at byte zero or immediately after an initial byte order mark as a line comment. Reject misplaced script headers. Recognize comments before operator runs. A comment can start immediately after an operator ending in a star. Count nested block delimiters without recursion. Leave the newline after a line comment for the next token.
3. Match quoted text and hash delimiters. Keep a whole string as one token. Recognize simple escapes and Unicode scalars. Report active interpolation, invalid escapes, unclosed comments or strings and extended regex delimiters at their starting byte.
4. Separate a pound macro from its name. Group the seven directive keywords listed below. Preserve unclassified characters as unknown tokens.

This is a scanner for a subset. It does not establish valid Swift syntax. Multiline string boundaries do not validate indentation. Active line continuations are unsupported. Reject backtick identifiers before their contents can start a false comment or string. Generic type endings and key paths can combine punctuation that SwiftParser splits in context. A bare regex can be mistaken for a comment or string and hide later code. Keep unsupported syntax out of edits.

For hash-delimited strings, only three opening quotes immediately followed by a line break start a multiline string. Treat U+FFF9 through U+FFFD as unknown outside comments and strings. The Swift book includes them in the identifier range. Apple Swift 6.4.4 rejects them in identifiers.

An attached `!` or `?` forms one postfix token. A space, nonbreaking space, horizontal tab, line break, null byte, comment, opening delimiter or separator breaks attachment. A final vertical tab, form feed or byte order mark keeps the mark attached. Keep U+00A0 as an unknown token because Swift warns about it. Other operators can contain either mark after the first character.

The scanner takes linear time. It can look ahead across a possible fraction before committing to a token. It uses constant auxiliary space apart from its output. Behavior tests check literal, identifier, operator and comment boundaries. Flow tests cover exact byte reconstruction, generated delimiter counts, mixed scalars and 4096 nested comments.

The scan method returns the start of the failing fragment in a SyntaxFailure. The tokens method keeps its existing string error by returning the reason. Generated behavior tests place an unfinished comment after Unicode, line endings and up to 64 spaces. They check the original offset, the message and the complete control.

## Names, directives and numbers

A dollar followed by a valid name character starts one word.
This covers closure arguments like `$0` and projected values like `$isActive`.
A dollar may also continue a word. Keep a lone dollar unknown.

Match an ASCII run of letters and underscores after the pound sign.
Group only `#if`, `#elseif`, `#else`, `#endif`, `#available`, `#unavailable` and `#sourceLocation`.
For a macro like `#file`, keep the pound sign separate from the next word.
A hash before a quote or slash still belongs to a string or regex delimiter.

Read a decimal, binary, octal or hexadecimal digit run with underscores.
A decimal can include a fraction and a signed or unsigned decimal exponent.
A hexadecimal fraction requires a binary exponent.
Do not take the leading digits of a member name such as `description` as a hexadecimal fraction.
A preceding member period keeps both indices in `pair.0.1` separate.
Comments and whitespace preserve this context. A range operator starts a new expression.

NumberContext keeps version components separate in the arguments of `#available` and `#unavailable`.
After an at sign, the same rule applies to `available`, `backDeployed`, `_backDeploy`, `_spi_available` and `_originallyDefinedIn`.
The context ends at the closing parenthesis. A new opening parenthesis, brace or statement separator also clears a malformed version list.
In the `_specialize` attribute, a top-level `availability` label and colon start a version list.
A semicolon ends that list and resumes the outer arguments. Either parenthesis or a brace ends the version context.
The scanner counts nested target arguments. A target named `availability` keeps its own arguments and leaves the next label visible.
A brace discards an unfinished specialization even inside the target arguments.
Ordinary calls, other attributes and compiler conditions still allow decimal fractions.

The scanner classifies spans. It does not validate numeric values or diagnose every malformed number.
An incomplete exponent or missing first digit leaves the suffix for the next token.
These token boundaries do not expand the declarations accepted by [Parser](Parser.md).

Tests cover generated long names, exponents, range operators, mixed comments and malformed suffixes.
Command tests preserve the significant spellings through a verified line ending conversion.
They reject unsupported declarations before changing any earlier line.
