# Parser

Parser recognizes a limited set of top-level Swift statements. Its only dependency is [Entities](Entities.md). The caller supplies the complete token stream from a successful [Lexer](Lexer.md) scan of the same source. Parser relies on the scanner for token classification, nested comments, single-line string delimiters and escape validation. Ranges alone cannot prove the token source.

1. Verify that each nonempty range starts at the end of the previous token. Require exact coverage through the last byte. Reject null bytes and unknown input apart from an initial byte order mark.
2. Collect at most four significant tokens on a line. Skip spaces, horizontal tabs and comments. Allow a script header at byte zero. Decline a script header after a byte order mark because the compiler and SwiftParser disagree. A carriage return or line feed in trivia ends the line, even inside a block comment.
3. Validate each declaration. Record only the spans for unconditional declarations. Check all conditional branches and replace each outer conditional region with a single boundary.
4. Reject the entire result if any line is unsupported or a conditional remains open.

## Supported forms

| Form | Limits | Result |
| --- | --- | --- |
| `import Name` | One unescaped module name other than the wildcard | Original module range |
| `let name=1` or `var name = true` | One name or wildcard and one decimal integer, Boolean or single-line string literal | Range from the end of the name to the start of the literal |
| `#if` and `#elseif` | A separate ASCII flag or Boolean with no expression and at most 255 open regions | Start a region or continue one before its else branch |
| `#else` | At most once per open region | Start the final branch |
| `#endif` | One per open region | Close the innermost region |

A name cannot contain a dollar sign or be an unescaped reserved word. A number in a binding must still be a decimal integer even when the scanner groups a different number into one literal. Flags also exclude the wildcard and `await`. Assignment accepts spaces and horizontal tabs on both sides or no gap on either side. Reject comments inside this range. Reject controls in quoted text. Type annotations, generics, other expressions, key paths, regex literals, multiline strings and attributes are outside this grammar. The parser does not resolve types or imports.

The parser uses one bounded line buffer and one stack entry per open region. It never recurses. Behavior tests exercise ranges, trivia, declarations and branch order. Flow tests verify exact Unicode byte offsets, whole-file failure, invalid token classifications, broken ranges, the 255-region limit, rejection of 4096 nested regions and all pairs of horizontal gap lengths through twelve.

The parse method returns a SyntaxFailure. The statements method returns the same explanation as a string. Invalid ranges refer to the end of the validated prefix. Unsupported tokens use their start. Malformed statements identify their first significant fragment. Each open condition keeps the start of its directive and whether its final branch has begun. An absent terminator points to the innermost open directive. Tests check the offset separately from the explanation.
