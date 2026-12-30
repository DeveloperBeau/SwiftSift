# Lexer

Lexer depends only on [Entities](Entities.md). It scans a UTF-8 buffer without allocating a copy of the text. It returns contiguous token spans. Each span uses the original byte offsets. An error discards the partial stream.

1. Classify the leading scalar using the [Swift lexical grammar](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/lexicalstructure/). Group identifiers, operators, decimal digit runs and whitespace. Keep the leading byte order mark separate.
2. Treat `#!` on the first line at byte zero or immediately after an initial byte order mark as a line comment. Reject misplaced script headers. Recognize comments before operator runs. A comment can start immediately after an operator ending in a star. Count nested block delimiters without recursion. Leave the newline after a line comment for the next token.
3. Match quoted text and hash delimiters. Keep a whole string as one token. Recognize simple escapes and Unicode scalars. Report active interpolation, invalid escapes, unclosed comments or strings and extended regex delimiters at their starting byte.
4. Keep directives together. Preserve unclassified characters as unknown tokens.

This is a scanner for a subset. It does not establish valid Swift syntax. Multiline string boundaries do not validate indentation. Active line continuations are unsupported. Decimal runs do not validate numeric syntax. Reject backtick identifiers before their contents can start a false comment or string. Dollar-prefixed names and expressions can span several tokens. Generic type endings and key paths can combine punctuation that SwiftParser splits in context. A bare regex can be mistaken for a comment or string and hide later code. Keep unsupported syntax out of edits.

For hash-delimited strings, only three opening quotes immediately followed by a line break start a multiline string. Treat U+FFF9 through U+FFFD as unknown outside comments and strings. The Swift book includes them in the identifier range. Apple Swift 6.4.4 rejects them in identifiers.

An attached `!` or `?` forms one postfix token. A space, nonbreaking space, horizontal tab, line break, null byte, comment, opening delimiter or separator breaks attachment. A final vertical tab, form feed or byte order mark keeps the mark attached. Keep U+00A0 as an unknown token because Swift warns about it. Other operators can contain either mark after the first character.

The scanner advances once through each run. It uses constant auxiliary space apart from its output. Behavior tests check literal, identifier, operator and comment boundaries. Flow tests cover exact byte reconstruction, generated delimiter counts, mixed scalars and 4096 nested comments.

The scan method returns the start of the failing fragment in a SyntaxFailure. The tokens method keeps its existing string error by returning the reason. Generated behavior tests place an unfinished comment after Unicode, line endings and up to 64 spaces. They check the original offset, the message and the complete control.
