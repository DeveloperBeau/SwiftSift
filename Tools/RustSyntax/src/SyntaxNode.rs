/// A declaration or dependency boundary in a Rust source file.
pub enum SyntaxNode<'a> {
    /// A name and its declaration context.
    declaration {
        /// The identifier without its raw prefix.
        name: &'a str,
        /// Whether the declaration names a type or constant.
        isUpper: bool,
        /// Whether the declaration exports a type.
        isPublicType: bool,
    },
    /// A module declared by the package.
    module(&'a str),
    /// A root in a use statement.
    import(&'a str),
    /// A qualified path segment.
    path(&'a str),
    /// An explicit external crate declaration.
    externalCrate,
}
