#[path = "../src/Documentation.rs"]
mod Documentation;
#[path = "../src/Naming.rs"]
#[allow(dead_code)]
mod Naming;

use std::collections::BTreeSet;

const ArchitectureIndex: &str = "Documentation/Architecture/README.md";
const LearningsIndex: &str = "Documentation/Learnings/README.md";
const PolicyPage: &str = "Documentation/Architecture/Policy.md";
const Register: &str = "# Policy\n## Acronym register\nURL HTML HTTP JSON SDK API CLI UUID ID";

fn pages() -> BTreeSet<String> {
    [
        "README.md",
        "standards.md",
        ArchitectureIndex,
        LearningsIndex,
        PolicyPage,
        "Documentation/Learnings/Policy.md",
        "Documentation/Architecture/RustSyntax.md",
        "Documentation/Learnings/RustSyntax.md",
        "Tools/Policy/src/main.rs",
    ]
    .into_iter()
    .map(String::from)
    .collect()
}

fn check(paths: &BTreeSet<String>, page: &str, body: &str) -> Result<(), String> {
    Documentation::audit(paths, &["Policy", "RustSyntax"], |name| {
        Ok(if name == page {
            body
        } else if name == PolicyPage {
            Register
        } else if name.ends_with("/README.md") {
            "[checker](Policy.md)\n[syntax](RustSyntax.md)"
        } else {
            ""
        }
        .into())
    })
}

#[test]
fn relativeLinksStayInsideTheRepository() {
    let mut paths = pages();
    paths.insert(".hidden".into());
    paths.insert("Tools/.private/file".into());
    paths.insert("local.override.md".into());
    for name in ["%2e%2e/file", "folder\\Policy.md", "ftp:guide"] {
        paths.insert(format!("Documentation/Learnings/{name}"));
    }
    let page = "Documentation/Learnings/Policy.md";
    assert_eq!(
        check(
            &paths,
            page,
            "[one](./README.md) [two](../../standards.md#tests) [three](../Architecture/Policy.md?q=x) [code](../../Tools/Policy/src/main.rs) [here](#tests) [site](https://example.org/users/demo) [web](http://example.org)"
        ),
        Ok(())
    );
    for target in [
        "../../../standards.md",
        "missing.md",
        "readme.md",
        "../../.hidden",
        "../../Tools/.private/file",
        "../../local.override.md",
        "../../README.md/",
        "..//Architecture/Policy.md",
        "%2e%2e/file",
        "folder\\Policy.md",
        "ftp:guide",
        "",
    ] {
        assert_eq!(
            check(&paths, page, &format!("[one](README.md) [two]({target})")),
            Err(format!("{page}: invalid link {target}")),
            "{target}"
        );
    }
    assert_eq!(
        check(&paths, page, "[bad](guide"),
        Err(format!("{page}: incomplete link"))
    );
}

#[test]
fn indexesRequireBothModulesAndExistingPages() {
    for name in [
        "README.md",
        "standards.md",
        ArchitectureIndex,
        LearningsIndex,
    ] {
        let mut paths = pages();
        paths.remove(name);
        assert_eq!(check(&paths, "", ""), Err(format!("missing {name}")));
    }
    for page in [ArchitectureIndex, LearningsIndex] {
        for (entry, missing) in [("Policy", "RustSyntax"), ("RustSyntax", "Policy")] {
            assert_eq!(
                check(&pages(), page, &format!("[link]({entry}.md)")),
                Err(format!("{page}: missing entry {missing}"))
            );
            let mut paths = pages();
            paths.remove(&page.replace("README", entry));
            assert_eq!(
                check(&paths, "", ""),
                Err(format!("{page}: invalid link {entry}.md"))
            );
        }
    }
}

#[test]
fn onlyTheRegisterCanSupplyAcronyms() {
    for body in [
        Register.replace(" UUID", ""),
        Register.replace(" API", " Api"),
        format!("{Register} XYZ"),
        Register.replace(" ID", "\n## Other\nID"),
        Register.replace("## Acronym register", "## Notes"),
    ] {
        assert_eq!(
            check(&pages(), PolicyPage, &body),
            Err(format!("{PolicyPage}: incomplete acronym register")),
            "{body}"
        );
    }
    assert_eq!(
        check(&pages(), PolicyPage, &format!("{Register}\n## Other\nXYZ")),
        Ok(())
    );
}

#[test]
fn privateLocationsAndHandlesHavePublicNearMisses() {
    let paths = pages();
    for token in [
        format!("{}folder", "~/"),
        format!("{}folder", "$HOME/"),
        format!("C:{}folder", '\\'),
        format!("d:{}folder", '/'),
        format!("file:{}folder", "///"),
        format!("{}host\\share", "\\\\"),
        format!("{}owner", '@'),
        format!("node.{}", "local"),
        format!("host.{}.", "lan"),
        format!("http://guest@node.{}:8080", "LOCAL"),
        format!("{}:1234", "localhost"),
        format!("path={}folder", '/'),
        format!("**{}folder**", '/'),
        format!("|{}folder|", '/'),
        format!("path:{}folder", '/'),
        format!("node.{};", "local"),
        format!("http://guest@{}/status", "localhost"),
        format!("https://node.{}?page", "local"),
        format!("https://node.{}#section", "local"),
        format!("node.{},", "local"),
        format!("node.{}.:8080", "local"),
        format!("{}folder", "${HOME}/"),
        format!("<{}folder/item>", '/'),
        format!("</div>{}folder/item", '/'),
        format!("{}folder>", '/'),
        format!("<{}9folder>", '/'),
    ] {
        assert_eq!(
            check(&paths, "standards.md", &token),
            Err("standards.md: private identifier".into()),
            "{token}"
        );
    }
    for token in [
        "folder/users/item",
        "local",
        "node.localhost",
        "a@b.example",
        "@",
        "./folder",
        "https://example.org/home/item",
        "a / b",
        "// comment",
        "/// doc",
        "/* x */",
        "a \\* b",
        "\\n",
        "</div>",
        "<h2>Title</h2></custom-element>",
        "🦀:text",
    ] {
        assert_eq!(check(&paths, "standards.md", token), Ok(()), "{token}");
    }
}

#[test]
fn generatedPathsDistinguishPresentMissingAndEscapedFiles() {
    let mut paths = pages();
    for index in 0..128 {
        let path = format!("folder{index}/é{index}.md");
        paths.insert(path.clone());
        for (prefix, valid) in [
            ("./", true),
            ("folder/../", true),
            ("../", false),
            ("other/", false),
        ] {
            let target = format!("{prefix}{path}");
            let expected = if valid {
                Ok(())
            } else {
                Err(format!("README.md: invalid link {target}"))
            };
            assert_eq!(
                check(&paths, "README.md", &format!("[page]({target})")),
                expected,
                "{target}"
            );
        }
    }
}

#[test]
fn readsEachPublicPageOnceAndStopsAtTheFirstFailure() {
    let mut paths = pages();
    paths.insert("A.override.md".into());
    let mut reads = Vec::new();
    let result = Documentation::audit(&paths, &["Policy", "RustSyntax"], |name| {
        reads.push(name.to_string());
        match name {
            PolicyPage => Ok(Register.into()),
            ArchitectureIndex | LearningsIndex => {
                Ok("[one](Policy.md) [two](RustSyntax.md)".into())
            }
            "README.md" => Err("read failed".into()),
            _ => Ok(String::new()),
        }
    });
    assert_eq!(result, Err("read failed".into()));
    assert_eq!(
        reads,
        [
            PolicyPage,
            ArchitectureIndex,
            "Documentation/Architecture/RustSyntax.md",
            "Documentation/Learnings/Policy.md",
            LearningsIndex,
            "Documentation/Learnings/RustSyntax.md",
            "README.md"
        ]
    );
}

#[test]
fn docCDirectivesOnlyBelongOnTheGuideLandingPage() {
    let mut paths = pages();
    let root = "Documentation/SwiftSift.docc/SwiftSift.md";
    let article = "Documentation/SwiftSift.docc/Install.md";
    paths.insert(root.into());
    paths.insert(article.into());
    let directives = "@Metadata {\n    @TechnologyRoot\n}";
    assert_eq!(check(&paths, root, directives), Ok(()));
    assert_eq!(
        check(&paths, article, directives),
        Err(format!("{article}: private identifier"))
    );
    for bad in [
        "@Metadata { @person",
        "    @TechnologyRoot @person",
        "    @TechnologyRoot\n@person",
        "@Metadata {\n    @TechnologyRoot\n}\n@person",
        "    @TechnologyRoot\n[bad](file:///name)",
    ] {
        assert_eq!(
            check(&paths, root, bad),
            Err(format!("{root}: private identifier")),
            "{bad}"
        );
    }
    for index in 0..128 {
        for prefix in ["@Metadata", "    @TechnologyRoot"] {
            let imitation = format!("{prefix}{index}");
            assert_eq!(
                check(&paths, root, &imitation),
                Err(format!("{root}: private identifier")),
                "{imitation}"
            );
        }
        assert_eq!(check(&paths, root, directives), Ok(()));
    }
}
