# Lexer

Lexer depends only on [Entities](Entities.md). It scans a UTF-8 buffer without allocating a copy of the text. It returns contiguous token spans. Each span uses the original byte offsets. An error discards the partial stream.

1. Classify the leading scalar using the [Swift lexical grammar](https://docs.swift.org/swift-book/documentation/the-swift-programming-language/lexicalstructure/). Group identifiers, operators, numeric literals and whitespace. Keep the leading byte order mark separate.
2. Treat `#!` on the first line at byte zero or immediately after an initial byte order mark as a line comment. Reject misplaced script headers. Recognize comments before operator runs. A comment can start immediately after an operator ending in a star. Count nested block delimiters without recursion. Leave the newline after a line comment for the next token.
3. Match quoted text and hash delimiters. Recognize simple escapes and Unicode scalars. Report invalid escapes and unclosed comments or strings at their starting byte. The declaration scan rejects hash-delimited regex literals.
4. Separate a pound macro from its name. Group the seven directive keywords listed below. Preserve unclassified characters as unknown tokens.

This is a scanner for a subset. It does not establish valid Swift syntax. The declaration scan keeps a whole string as one token and does not validate multiline indentation. It rejects interpolation, line continuations and backtick identifiers. Generic type endings and key paths can combine punctuation that SwiftParser splits in context. A bare slash can be ambiguous outside the supported single-line patterns. Keep unsupported syntax out of edits.

For hash-delimited strings, only three opening quotes immediately followed by a line break start a multiline string. Treat U+FFF9 through U+FFFD as unknown outside comments and strings. The Swift book includes them in the identifier range. Apple Swift 6.4.4 rejects them in identifiers.

An attached `!` or `?` forms one postfix token. A space, nonbreaking space, horizontal tab, line break, null byte, comment, opening delimiter or separator breaks attachment. A final vertical tab, form feed or byte order mark keeps the mark attached. Keep U+00A0 as an unknown token because Swift warns about it. Other operators can contain either mark after the first character.

The scanner takes linear time. It may look ahead to the first unescaped slash or line break. It can look ahead across a possible fraction before committing to a token. The declaration scan uses constant auxiliary space apart from its output. Behavior tests check literal, identifier, operator and comment boundaries. Flow tests cover exact byte reconstruction, generated delimiter counts, mixed scalars and 4096 nested comments.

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

## Quoted source for selected rules

The scanForRules method keeps a backtick name as one word with both delimiters.
It rejects missing delimiters, empty names, controls, backslashes, unsupported whitespace and names made entirely of operators.

When a detached combining mark starts a token, scanForRules groups it with the following identifier characters.
Swift recovers that text as one name. A keyword in the name has no separate role.
The declaration scan keeps an initial combining mark as an unknown scalar.
Both scans keep a combining mark attached to a preceding identifier or operator.

The scanner divides a string into delimiters, segments and layout.
An active interpolation contributes its escape, optional hashes, opening parenthesis, Swift tokens and closing parenthesis.
Only a backslash with the opening hash count activates the escape.
A decoded carriage return or line feed also ends a segment.
The scanner preserves the original escape spelling.

The closing quotes determine the required indentation of multiline content.
An ordinary multiline string cannot end in a line continuation.
In a raw multiline string the final continuation includes a backslash and the matching hashes.
Its layout token includes the optional horizontal space, the line break and the closing indentation.
Extra spaces before the escape stay in the content.
A blank line with no spaces needs no indentation. A line with spaces must supply the full prefix.
The scanner reserves one range per nonempty content line and adjusts the start of its first segment on closing.
It discards empty ranges before returning the complete stream.
Memory for the open multiline strings grows with their line count.
Indentation checks apply to literal content. Swift expressions inside interpolations have their own whitespace tokens.

Each nested expression has an independent number context.
It counts parentheses, brackets and braces outside strings and comments.
A missing or mismatched closing delimiter discards the whole scan.
At most 32 interpolation levels and 1024 open delimiters in each expression are accepted.
The scanner recognizes single-line bare regex literals at a detached slash, including after a prefix operator.
It separates both slashes and preserves the pattern as one literal. Quotes and brackets inside it stay in the pattern.
A slash next to a comment opener, a line break or an unmatched closing parenthesis can end the search.
PatternContext distinguishes operands, member names, operator declarations and positions that take a value.
A postfix operator or a member such as `value.in` leaves an operand on the left.
The markers in `try!` and `try?` still allow a value. So do `while`, `switch` and `where`.
BareSlash keeps an entire spaced binary operator such as `-/+/` together after an operand.
Raw tabs interrupt a bare pattern. Nested character classes protect internal closing parentheses.
The scanner accepts compact division. It rejects unresolved detached slashes inside interpolations.
A prefix before a slash cannot suppress this check.
It does not validate regex syntax. The boundary rules still check for ambiguous directives at the opening slash.

QuotedSource tests check exact spans, physical and escaped line endings, nested comments, regex literals, refusal offsets and both limits.
Generated fragments combine raw delimiters, mixed line endings, incomplete interpolations and Unicode.
The command tests distinguish directives in comments from markers in quoted text.

## Hash-delimited regex literals

Only scanForRules accepts a regex that begins with one or more hashes followed by a slash.
The opening hashes, opening slash, closing slash and closing hashes have the patternDelimiter role.
A nonempty body is one literal token. An empty body creates no empty span.

The first unescaped slash followed by enough hashes closes the pattern.
A shorter hash run stays in the body. An extra closing hash fails the scan.
An odd number of backslashes before the slash protects it. An even number leaves it active.
Comment openers, quotes, parentheses and apparent interpolation in the body remain pattern text.

A line break after the opening slash and optional spaces or horizontal tabs starts a multiline pattern.
The closing delimiter must be on a line with only spaces or tabs before it.
A single-line interpolation cannot contain that physical line break.
The scanner accepts leading tabs and multiline tabs. It rejects an internal tab in a single-line pattern.
Other ASCII controls fail at their original byte offsets.

The body scan uses constant additional space. Each candidate consumes a distinct run of hashes.
It does not parse the regex language or validate matches.
Tests vary the delimiter count, escape parity, line endings, controls and incomplete closers.
Command tests check casts, directive markers and preservation of verified line endings.

## Slash operators in arguments

Swift accepts `[1, 2].reduce(1, /)` inside a string interpolation.
The slash names the operator passed as the second argument.
A complete bare regex takes precedence. A comma between its two slashes stays inside the regex.

A slash that cannot complete a pattern can be part of an operator argument.
The scanner checks the preceding argument separator and the innermost open delimiter.
The argument can start at the interpolation, after an opening parenthesis, after a label colon or after a comma.
It must end at the next comma or closing parenthesis. The scanner looks past spaces and comments without removing them.
A comment still has its original span. A line break in whitespace still fails a single-line interpolation.
The scan still rejects ambiguous prefixes such as a slash followed by a name without a closing slash.

Generated cases combine operator spellings, comments and horizontal whitespace.
The command tests check later findings, unresolved slashes and exact bytes after a verified fix.
