use crate::Architecture;
use crate::Naming;

pub(crate) const Modules: [Architecture::Module; 13] = [
    Architecture::Module {
        name: "Policy",
        folder: "Tools/Policy",
        ring: Architecture::Ring::tooling,
        implements: &[],
    },
    Architecture::Module {
        name: "RustSyntax",
        folder: "Tools/RustSyntax",
        ring: Architecture::Ring::tooling,
        implements: &[],
    },
    Architecture::Module {
        name: "Entities",
        folder: "Entities",
        ring: Architecture::Ring::entities,
        implements: &[],
    },
    Architecture::Module {
        name: "Domain",
        folder: "Domain",
        ring: Architecture::Ring::interfaces,
        implements: &[],
    },
    Architecture::Module {
        name: "Lexer",
        folder: "Lexer",
        ring: Architecture::Ring::domain,
        implements: &[],
    },
    Architecture::Module {
        name: "Parser",
        folder: "Parser",
        ring: Architecture::Ring::domain,
        implements: &[],
    },
    Architecture::Module {
        name: "Rules",
        folder: "Rules",
        ring: Architecture::Ring::domain,
        implements: &[],
    },
    Architecture::Module {
        name: "EditSafety",
        folder: "EditSafety",
        ring: Architecture::Ring::domain,
        implements: &[],
    },
    Architecture::Module {
        name: "LocalFiles",
        folder: "LocalFiles",
        ring: Architecture::Ring::infrastructure,
        implements: &["Domain"],
    },
    Architecture::Module {
        name: "Check",
        folder: "Check",
        ring: Architecture::Ring::feature,
        implements: &[],
    },
    Architecture::Module {
        name: "Fix",
        folder: "Fix",
        ring: Architecture::Ring::feature,
        implements: &[],
    },
    Architecture::Module {
        name: "CLI",
        folder: "CLI",
        ring: Architecture::Ring::composition,
        implements: &[],
    },
    Architecture::Module {
        name: "Preferences",
        folder: "Preferences",
        ring: Architecture::Ring::domain,
        implements: &[],
    },
];

pub(crate) fn auditWith<Input: Sync>(
    files: &[(String, Input)],
    graph: &[Architecture::Module],
    read: &(impl Fn(&Input) -> Result<String, String> + Sync),
) -> Result<(), String> {
    for (path, _) in files {
        if !graph.iter().any(|m| {
            path == &format!("{}/Cargo.toml", m.folder)
                || (path.ends_with(".rs")
                    && ["src", "tests"]
                        .iter()
                        .any(|dir| path.starts_with(&format!("{}/{dir}/", m.folder))))
        }) {
            return Err(format!("unregistered file {path}"));
        }
    }
    for module in graph {
        let manifest = format!("{}/Cargo.toml", module.folder);
        let body = &files
            .iter()
            .find(|(path, _)| path == &manifest)
            .ok_or_else(|| format!("missing {manifest}"))?
            .1;
        let declared = Architecture::dependencies(&read(body)?, module, graph)
            .map_err(|e| format!("{manifest}: {e}"))?;
        let mut local = std::collections::BTreeSet::from([module.name]);
        let folder = format!("{}/", module.folder);
        let sources: Vec<_> = files
            .iter()
            .filter(|(path, _)| path.starts_with(&folder) && path.ends_with(".rs"))
            .collect();
        let batches = inspect(&sources, module.name, graph, read)?;
        for batch in &batches {
            local.extend(batch.modules.iter().map(String::as_str));
        }
        for (path, root, direct) in batches.iter().flat_map(|batch| &batch.imports) {
            Architecture::imports(root, *direct, &declared, graph, &local)
                .map_err(|e| format!("{path}: {e}"))?;
        }
    }
    Ok(())
}

pub(crate) fn outcome(report: Result<(), String>) -> (u8, String) {
    match report {
        Ok(()) => (0, "Policy passed".into()),
        Err(message) => (1, message),
    }
}

#[derive(Default)]
struct References<'a> {
    modules: Vec<String>,
    imports: Vec<(&'a str, String, bool)>,
}

fn inspect<'a, Input: Sync>(
    sources: &[&'a (String, Input)],
    owner: &str,
    graph: &[Architecture::Module],
    read: &(impl Fn(&Input) -> Result<String, String> + Sync),
) -> Result<Vec<References<'a>>, String> {
    // Keep small projects serial. Joining in input order preserves the first diagnostic.
    if sources.len() < 32 {
        return Ok(vec![scan(sources, owner, graph, read)?]);
    }
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for group in sources.chunks(sources.len().div_ceil(8)) {
            workers.push(
                std::thread::Builder::new()
                    .spawn_scoped(scope, move || scan(group, owner, graph, read))
                    .map_err(|e| e.to_string())?,
            );
        }
        workers
            .into_iter()
            .map(|worker| worker.join().map_err(|_| "policy worker failed")?)
            .collect()
    })
}

fn scan<'a, Input: Sync>(
    sources: &[&'a (String, Input)],
    owner: &str,
    graph: &[Architecture::Module],
    read: &(impl Fn(&Input) -> Result<String, String> + Sync),
) -> Result<References<'a>, String> {
    use RustSyntax::SyntaxNode;
    let mut output = References::default();
    for &(path, body) in sources {
        let stem = path.rsplit('/').next().unwrap().trim_end_matches(".rs");
        let mut seen = false;
        RustSyntax::visit(&read(body)?, |node| {
            match node {
                SyntaxNode::declaration {
                    name,
                    isUpper,
                    isPublicType,
                } => Naming::check(name, isUpper, isPublicType, stem, &mut seen)?,
                SyntaxNode::module(name) => {
                    if graph.iter().any(|m| m.name == name && m.name != owner) {
                        return Err(format!("shadowed module {name}"));
                    }
                    output.modules.push(name.to_owned());
                }
                SyntaxNode::import(root) => {
                    output.imports.push((path.as_str(), root.to_owned(), true))
                }
                SyntaxNode::path(root) if graph.iter().any(|m| m.name == root) => {
                    output.imports.push((path.as_str(), root.to_owned(), false))
                }
                SyntaxNode::externalCrate => return Err("external crate alias".into()),
                _ => (),
            }
            Ok(())
        })
        .map_err(|e| format!("{path}: {e}"))?;
    }
    Ok(output)
}
