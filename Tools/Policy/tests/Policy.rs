#[path = "../src/Architecture.rs"]
mod Architecture;
#[path = "../src/Naming.rs"]
mod Naming;
#[path = "../src/Policy.rs"]
mod Policy;

use crate::Architecture::{Module, Ring};

fn module(name: &'static str, ring: Ring) -> Module<'static> {
    Module {
        name,
        folder: name,
        ring,
        implements: &[],
    }
}

fn run(source: &str, dependencies: &str) -> (u8, String) {
    let graph = [
        module("Values", Ring::entities),
        module("Job", Ring::feature),
        module("Disk", Ring::infrastructure),
    ];
    let files = [
        (
            "Job/Cargo.toml".into(),
            format!("[package]\nname = \"Job\"\n[dependencies]\n{dependencies}"),
        ),
        (
            "Values/Cargo.toml".into(),
            "[package]\nname = \"Values\"".into(),
        ),
        (
            "Disk/Cargo.toml".into(),
            "[package]\nname = \"Disk\"".into(),
        ),
        ("Job/src/Job.rs".into(), source.into()),
    ];
    Policy::outcome(audit(&files, &graph))
}

#[test]
fn everyRingRejectsUnapprovedDirections() {
    use self::Ring::*;
    let rings = [
        entities,
        interfaces,
        domain,
        infrastructure,
        shared,
        feature,
        composition,
        tooling,
    ];
    let expected = [
        "00000000", "10000000", "10000000", "11000000", "10000000", "11001000", "11111100",
        "00000000",
    ];
    for (i, source) in rings.iter().enumerate() {
        for (j, target) in rings.iter().enumerate() {
            let mut from = module("From", *source);
            from.implements = &["To"];
            assert_eq!(
                Architecture::allows(&from, &module("To", *target)),
                expected[i].as_bytes()[j] == b'1',
                "edge {i} to {j}"
            );
        }
    }
    assert!(!Architecture::allows(
        &module("Disk", infrastructure),
        &module("Other", interfaces)
    ));
    let root = module("Root", composition);
    assert!(!Architecture::allows(&root, &root));
}

#[test]
fn declarationsAndImportsMustBothAgree() {
    let edge = "Values = { path = \"../Values\" }";
    let ok = (0, "Policy passed".into());
    assert_eq!(run("pub use Values::Item as Data;", edge), ok);
    assert_eq!(
        run("pub use Values::Item as Data;", ""),
        (1, "Job/src/Job.rs: undeclared import Values".into())
    );
    assert_eq!(
        run("fn read() { Disk::read(); }", edge),
        (1, "Job/src/Job.rs: undeclared path Disk".into())
    );
    assert_eq!(
        run("", "Disk = { path = \"../Disk\" }"),
        (1, "Job/Cargo.toml: forbidden edge Job -> Disk".into())
    );
    assert_eq!(run("pub use ::Values::Item;", edge), ok);
    for bad in [
        "use Disk as Data;",
        "pub use r#Disk::Item;",
        "extern crate Disk as Data;",
        "mod Disk;",
        "use Unknown;",
        "use {Disk, Values};",
    ] {
        assert_eq!(run(bad, edge).0, 1, "{bad}");
    }
}

#[test]
fn unknownFilesAndDisguisedManifestsFailClosed() {
    let files = [("Hidden/Cargo.toml".into(), String::new())];
    assert_eq!(
        audit(&files, &Policy::Modules),
        Err("unregistered file Hidden/Cargo.toml".into())
    );
    assert_eq!(
        audit(&[], &Policy::Modules),
        Err("missing Tools/Policy/Cargo.toml".into())
    );
    for bad in [
        "Alias = { package = \"Disk\" }",
        "Values = { path = \"../Disk\" }",
        "[target.'cfg(unix)'.dependencies]",
        "[dependencies.Hidden]",
        "[dev-dependencies]\nDisk = {}",
        "[build-dependencies]\nDisk = {}",
        "Values = { package = \"Disk\", path = \"../Values\" }",
    ] {
        assert_eq!(run("", bad).0, 1, "{bad}");
    }
}

#[test]
fn literalsAndCommentsCannotCreateOrHideImports() {
    let safe = r###"/* /* nested */ use Disk; */ fn read() { let text = r##"use Disk;"##; let c = '"'; } // use Disk;"###;
    assert_eq!(run(safe, ""), (0, "Policy passed".into()));
    assert_eq!(run(&format!("{safe}\nuse Disk;"), "").0, 1);
    for bad in ["/*", "\"", "r##\"", "'\\"] {
        assert_eq!(run(bad, "").0, 1);
    }
}

#[test]
fn namesAndFileOwnershipProduceSpecificFindings() {
    assert_eq!(
        run("pub struct Job; pub trait Other {}", ""),
        (1, "Job/src/Job.rs: multiple public types".into())
    );
    assert_eq!(
        run("pub struct Other;", ""),
        (1, "Job/src/Job.rs: expected Other.rs".into())
    );
    for good in [
        "pub struct Job { userID: u8 }",
        "fn htmlBody() {}",
        "struct URLReader;",
        "enum State { hasURL, isIdle }",
        "fn read() { let Some(value) = data; }",
        "struct Identity;",
    ] {
        assert_eq!(run(good, "").0, 0, "{good}");
    }
    for bad in [
        "fn bad_name() {}",
        "fn loadUrl() {}",
        "struct IReader;",
        "trait ReaderImpl {}",
        "type bad = u8;",
        "let _name = 1;",
        "let mut Wrong = 1;",
        "enum State { Bad }",
        "struct Job { bad_field: u8 }",
        "fn read(userId: u8) {}",
        "const ALL_CAPS: u8 = 0;",
    ] {
        assert_eq!(run(bad, "").0, 1, "{bad}");
    }
}

#[test]
fn generatedNamesAndEdgesStayIndependent() {
    let mut seed = 41u32;
    for _ in 0..256 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        let prefix = format!("/* 🦀 {seed} */ fn read{seed}() {{}}");
        assert_eq!(run(&prefix, "").0, 0);
        assert_eq!(run(&format!("{prefix} fn bad_{seed}() {{}}"), "").0, 1);
        let hidden = format!("pub use Missing{seed}::Value as Data;");
        assert_eq!(run(&hidden, "").0, 1);
        assert_eq!(run(&format!("// {hidden}"), "").0, 0);
        assert_eq!(run("", &format!("Hidden{seed} = {{}}")).0, 1);
    }
}

#[test]
fn declarationsDistinguishTypesFromBindings() {
    for source in [
        "const fn read() {}",
        "fn read(value: *const u8) {}",
        "fn read<T: Copy, U: Copy>(a: T, b: U) {}",
        "impl Job { fn read<T: Copy, U: Copy>(a: T, b: U) {} }",
        "fn read<T,U>() where T: Copy, U: Copy {}",
        "let Job { value } = job;",
        "if let None = data {}",
        "fn read() -> impl Sized + use<> {}",
        "impl std::str::FromStr for Job { fn from_str(value: &str) {} }",
        "struct Item { pub(crate) itemID: u8 }",
        "enum Mode { #[default] on }",
        "struct Map { values: Result<A, B>, count: u8 }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    for (source, bad) in [
        ("struct Job { pub(crate) bad_field: u8 }", "bad_field"),
        (
            "struct Job { #[allow(dead_code)] bad_field: u8 }",
            "bad_field",
        ),
        ("enum State { #[default] Bad }", "Bad"),
        ("const fn bad_name() {}", "bad_name"),
        ("fn read<T,U>(value: T, bad_name: U) {}", "bad_name"),
        ("fn from_str() {}", "from_str"),
        ("let bad_name = data;", "bad_name"),
    ] {
        assert_eq!(
            run(source, ""),
            (1, format!("Job/src/Job.rs: invalid name {bad}")),
            "{source}"
        );
    }
}

#[test]
fn rawCStringsCannotHideQualifiedPaths() {
    assert_eq!(run(r###"let source = cr#"use Disk;"#;"###, "").0, 0);
    assert_eq!(
        run(r###"let a = cr#"""#; Disk::read(); let b = cr#"""#;"###, ""),
        (1, "Job/src/Job.rs: undeclared path Disk".into())
    );
}

#[test]
fn ownPathsAreLocalButManifestSelfEdgesAreForbidden() {
    let ok = (0, "Policy passed".into());
    assert_eq!(
        run(
            "pub struct Job; impl Job { fn make() -> Self { Job::new() } }",
            ""
        ),
        ok
    );
    assert_eq!(run("use Job::Item;", ""), ok);
    assert_eq!(
        run("use Disk::Item;", ""),
        (1, "Job/src/Job.rs: undeclared import Disk".into())
    );
    assert_eq!(
        run("", "Job = { path = \"../Job\" }"),
        (1, "Job/Cargo.toml: forbidden edge Job -> Job".into())
    );
}

#[test]
fn lifetimeNamesCannotBecomeStaticDeclarations() {
    assert_eq!(
        run("struct Item { path: &'static Path }", ""),
        (0, "Policy passed".into())
    );
    assert_eq!(run("static Bad: u8 = 0;", "").0, 1);
}

#[test]
fn arrayLengthsPreserveTraitHeaders() {
    for source in [
        "impl TryFrom<[u8; 4]> for Item { fn try_from(value: [u8; 4]) {} }",
        "impl std::str::FromStr for [u8; 4] { fn from_str(value: &str) {} }",
        "impl External for Item { const MAX_SIZE: usize = 4; fn first_call() { impl Nested for Data { fn inner_call() {} } } fn second_call() {} }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(run("impl Item { const MAX_SIZE: usize = 4; }", "").0, 1);
}

#[test]
fn functionBoundsDoNotTurnTypesIntoFields() {
    for source in [
        "impl Item { fn read<F: Fn(u8), T: Copy>(a: F, b: T) {} }",
        "impl Item { fn read<F, T>(a: F, b: T) where F: Fn(u8) -> u8, T: Copy {} }",
        "impl Item { fn read<F: Fn(u8) -> u8, T: Copy>(a: F, b: T) {} }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(run("fn read<F: Fn(u8)>(a: F, Bad: u8) {}", "").0, 1);
}

#[test]
fn higherRankedBoundsDoNotExemptInherentMethods() {
    for source in [
        "impl<F: for<'a> Fn(&'a u8)> Item<F> { fn bad_name() {} }",
        "impl<F> Item<F> where F: for<'a> Fn(&'a u8) { fn bad_name() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
    }
    assert_eq!(
        run(
            "impl<F: for<'a> Fn(&'a u8)> External for Item<F> { fn required_name() {} }",
            ""
        )
        .0,
        0
    );
}

#[test]
fn qualifiedPointerTypesAreNotConstantDeclarations() {
    for source in [
        "fn read(value: *const std::ffi::c_void) {}",
        "fn read(value: *const crate::Job) {}",
        "fn read(item: &'static Job) {}",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(
        run("const bad_name: u8 = 0;", ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
}

#[test]
fn absoluteTypesKeepDeclarationChecks() {
    for (source, name) in [
        (
            "struct Job { bad_field: ::std::path::PathBuf }",
            "bad_field",
        ),
        ("fn read(bad_name: ::std::path::PathBuf) {}", "bad_name"),
        ("const bad_name: ::std::primitive::u8 = 0;", "bad_name"),
    ] {
        assert_eq!(
            run(source, ""),
            (1, format!("Job/src/Job.rs: invalid name {name}")),
            "{source}"
        );
    }
    assert_eq!(run("fn read(value: ::std::path::PathBuf) {}", "").0, 0);
}

#[test]
fn opaqueParametersDoNotExemptLoopBodies() {
    for source in [
        "fn read(v: impl Sized) { for i in 0..1 { fn bad_name() {} } }",
        "fn read(v: impl Sized) { for i in 0..1 { const bad_name: u8 = 0; } }",
        "fn inspect(source: &impl SourceReading) { for item in items { fn bad_name() {} } }",
        "fn make() -> (impl Sized, u8) { for item in items { fn bad_name() {} } }",
        "trait Reader { fn accept(value: impl Sized); } fn run() { for a in items { for b in items { fn bad_name() {} } } }",
        "fn read() { for bad_name in 0..1 {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
    }
}

#[test]
fn borrowedOpaqueInputsPreserveConstantChecks() {
    let source = "fn inspect(source: &impl SourceReading) { for item in items { const bad_const: u8 = 0; } }";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name bad_const".into())
    );
    assert_eq!(
        run(&source.replace("bad_const", "Limit"), ""),
        (0, "Policy passed".into())
    );
}

#[test]
fn constGenericBlocksKeepTraitHeaders() {
    for source in [
        "impl External<{ 1 + 2 }> for Item { fn required_name() {} }",
        "impl External for Item<{ 1 + 2 }> { fn required_name() {} }",
        "impl External<{ if 2 > 1 { 2 } else { 1 } }> for Item { fn required_name() {} }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(run("impl Item<{ 1 + 2 }> { fn bad_name() {} }", "").0, 1);
}

#[test]
fn unsafeTraitsStillHaveFileOwnership() {
    assert_eq!(
        run("pub unsafe trait Other {}", ""),
        (1, "Job/src/Job.rs: expected Other.rs".into())
    );
    assert_eq!(run("pub unsafe trait Job {}", "").0, 0);
}

#[test]
fn mutableBoundsKeepTypeNames() {
    for source in [
        "fn read<T>(value: T) where for<'a> &'a mut T: Iterator {}",
        "struct Item<T>(T); impl<T> Item<T> where for<'a> &'a mut T: Iterator { fn read() {} }",
        "fn read(mut value: u8) {}",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    for source in [
        "fn read(mut bad_name: u8) {}",
        "static mut bad_name: u8 = 0;",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
    }
}

#[test]
fn bindingModifiersPreserveLoopAndLocalChecks() {
    for source in [
        "fn read() { for mut bad_name in 0..1 {} }",
        "fn read() { for ref bad_name in 0..1 {} }",
        "fn read() { for ref mut bad_name in 0..1 {} }",
        "fn read() { let ref bad_name = 1; }",
        "fn read() { let ref mut bad_name = 1; }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
        assert_eq!(
            run(&source.replace("bad_name", "value"), ""),
            (0, "Policy passed".into()),
            "{source}"
        );
    }
}

#[test]
fn traitMethodsOwnTheirConstParameterNames() {
    for source in [
        "impl Reader for Item { fn read<const bad_name: usize>() {} }",
        "impl Reader for Item { fn read<T, const bad_name: usize>() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
        assert_eq!(
            run(&source.replace("bad_name", "Size"), ""),
            (0, "Policy passed".into()),
            "{source}"
        );
    }
    assert_eq!(
        run("impl Reader for Item { const MAX_SIZE: usize = 4; }", ""),
        (0, "Policy passed".into())
    );
}

#[test]
fn projectedTypesPreserveTraitMemberNames() {
    for source in [
        "impl std::str::FromStr for <Item as Owner>::Value { type Err = u8; fn from_str(value: &str) -> Result<Self, u8> { Err(1) } }",
        "impl External for <::std::vec::Vec<u8> as Owner>::Value { fn required_name() {} }",
        "impl External for <Item as Owner>::Value { const MAX_SIZE: usize = 1; }",
        "impl External for <&'a Item as Owner>::Value { fn required_name() {} }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    for source in [
        "impl<F: for<'a, 'b> Fn(&'a u8, &'b u8)> Item<F> { fn bad_name() {} }",
        "impl<F> Item<F> where F: for<'a> Fn(&'a u8) { fn bad_name() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
    }
}

#[test]
fn previousBoundsDoNotHideStaticBindings() {
    let source = "fn read<T>() where T: Copy {} static mut bad_name: u8 = 0;";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
    assert_eq!(run(&source.replace("bad_name", "count"), "").0, 0);
}

#[test]
fn pointerBoundsAreNotConstantDeclarations() {
    assert_eq!(
        run("fn read() where *const u8: Copy {}", ""),
        (0, "Policy passed".into())
    );
    assert_eq!(run("const bad_name: u8 = 0;", "").0, 1);
}

#[test]
fn enumHeadersSkipConstBlocks() {
    for source in [
        "enum State<const Size: usize = { 1 }> { Bad }",
        "enum State where [u8; { 1 }]: Sized { Bad }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
        assert_eq!(run(&source.replace("Bad", "ready"), "").0, 0);
    }
}

#[test]
fn patternPathsAreNotLocalNames() {
    assert_eq!(
        run("if let hash_map::Entry::Occupied(entry) = slot {}", "").0,
        0
    );
    assert_eq!(run("let bad_name: ::std::primitive::u8 = 0;", "").0, 1);
}

#[test]
fn rawNamesKeepKeywordAndImportChecksSeparate() {
    for input in [
        "fn read(r#type: u8) -> u16 { r#type as u16 }",
        "for r#type in items { drop(r#type); }",
    ] {
        assert_eq!(run(input, ""), (0, "Policy passed".into()));
    }
    assert_eq!(run("pub use r#Disk::Item;", "").0, 1);
    assert_eq!(run("fn r#bad_name() {}", "").0, 1);
}

#[test]
fn attributedGenericTypesAreNotFields() {
    assert_eq!(run("fn read<#[cfg(all())] T: Copy>(value: T) {}", "").0, 0);
    assert_eq!(run("struct Job { #[cfg(all())] bad_name: u8 }", "").0, 1);
}

#[test]
fn attributesPreserveConstParameterOwnership() {
    for source in [
        "impl Reader for Item { fn read<#[cfg(all())] const bad_name: usize>() {} }",
        "impl Reader for Item { fn read<T, #[cfg(all())] #[allow(unused)] const bad_name: usize>() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into())
        );
        assert_eq!(run(&source.replace("bad_name", "Size"), "").0, 0);
    }
    assert_eq!(
        run(
            "impl Reader for Item { #[cfg(all())] const MAX_SIZE: usize = 2; }",
            ""
        )
        .0,
        0
    );
    assert_eq!(
        run(
            "const Limit: usize = 2; enum State<const Size: usize = { Limit }> { idle }",
            ""
        )
        .0,
        0
    );
}

#[test]
fn closedMethodBoundsDoNotOwnAssociatedConstants() {
    for source in [
        "impl Reader for Item { fn read() where Self: Sized {} const MAX_SIZE: usize = 4; }",
        "impl Reader for Item { fn read<T>() where T: Copy {} const MAX_SIZE: usize = 4; }",
        "impl Reader for Item { fn read<T>() where T: Copy {} #[cfg(all())] const MAX_SIZE: usize = 4; }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()));
    }
}

#[test]
fn rawUseRemainsAnIdentifier() {
    for source in [
        "fn read(r#use: u8) {}",
        "let r#use = 1;",
        "use crate::r#use;",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(
        run("fn r#use() {} fn read() { r#use(); }", ""),
        (0, "Policy passed".into())
    );
    assert_eq!(
        run("use r#Disk::read;", ""),
        (1, "Job/src/Job.rs: undeclared import Disk".into())
    );
}

#[test]
fn rawModulesResolveWithoutShadowingDependencies() {
    assert_eq!(
        run("mod r#Disk;", ""),
        (1, "Job/src/Job.rs: shadowed module Disk".into())
    );
    assert_eq!(
        run("mod r#type {} use r#type::Item;", ""),
        (0, "Policy passed".into())
    );
    assert_eq!(
        run(
            "mod r#async { pub(crate) fn read() {} } use r#async::read;",
            ""
        ),
        (0, "Policy passed".into())
    );
    assert_eq!(
        run("mod r#Disk {}", ""),
        (1, "Job/src/Job.rs: shadowed module Disk".into())
    );
    assert_eq!(
        run("fn read() { r#Disk::read() }", ""),
        (1, "Job/src/Job.rs: undeclared path Disk".into())
    );
}

#[test]
fn unionBindingsAreNotTypeDeclarations() {
    assert_eq!(
        run("fn read() -> u16 { let union = 1u8; union as u16 }", ""),
        (0, "Policy passed".into())
    );
    assert_eq!(
        run("union bad_name { value: u8 }", ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
}

#[test]
fn discriminantTypesAreNotVariants() {
    for source in [
        "enum State { ready = size_of::<Result<u8, Data>>() as isize, idle = 1 }",
        "enum State { ready = pick::<u8, Data>(), idle = 100 }",
        "enum State { ready = <Item<u8, Data> as Trait>::VALUE, idle = 100 }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(
            run(&source.replace("idle", "Bad"), ""),
            (1, "Job/src/Job.rs: invalid name Bad".into()),
            "{source}"
        );
    }
    for source in [
        "enum State { ready = 1 << 2, Bad = 9 }",
        "enum State { ready = 8 >> 1, Bad = 9 }",
        "enum State { ready = pick::<{ 1 << 2 }, Data>(), Bad = 9 }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name Bad".into()),
            "{source}"
        );
    }
}

#[test]
fn rawLifetimesNeverIntroduceDeclarations() {
    for keyword in [
        "type", "static", "use", "impl", "enum", "for", "mod", "trait", "const",
    ] {
        let source = format!(
            "fn read<'r#{keyword}>(value: &'r#{keyword} str) -> &'r#{keyword} str {{ value }}"
        );
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
    }
    assert_eq!(
        run("impl<'r#for> Item<'r#for> { fn bad_name() {} }", ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
    assert_eq!(
        run("struct Item<'r#static> { path: &'r#static Path }", "").0,
        0
    );
}

#[test]
fn unionCastsKeepProjectedTypes() {
    let source = "fn read() -> u16 { let union = 1u8; union as <u8 as Owner>::Value }";
    assert_eq!(run(source, ""), (0, "Policy passed".into()));
    assert_eq!(run("union bad_name<T: Copy> { item: T }", "").0, 1);
}

#[test]
fn nestedEnumsPreserveOuterVariantChecks() {
    let source = "enum Outer { ready = { enum Inner { idle } 0 }, Bad = 1 }";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name Bad".into())
    );
    assert_eq!(run(&source.replace("Bad", "done"), "").0, 0);
    assert_eq!(
        run(&source.replace("idle", "Wrong"), ""),
        (1, "Job/src/Job.rs: invalid name Wrong".into())
    );
}

#[test]
fn operatorsCanPrecedeQualifiedPaths() {
    for prefix in ["-", "1 + ", "1 << ", "*", "1 as ", "1 >> ", "!"] {
        let source = format!(
            "enum State {{ ready = {prefix}<Item<u8, Data> as Trait>::VALUE, idle = 100 }}"
        );
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(run(&source.replace("idle", "Bad"), "").0, 1);
    }
    assert_eq!(run("enum State { ready = 1 << 2, Bad = 9 }", "").0, 1);
}

#[test]
fn unionMatchGuardsAreNotDeclarations() {
    for guard in ["{ true }", "<Item<u8, Data> as Trait>::READY"] {
        let source =
            format!("fn read() -> u8 {{ match 1u8 {{ union if {guard} => union, _ => 0 }} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()));
    }
    assert_eq!(run("union bad_name<T: Copy> { item: T }", "").0, 1);
}

#[test]
fn nestedItemsPreserveDeclarationHeaders() {
    assert_eq!(
        run(
            "impl Reader for Fixed<{ enum Inner { idle } 1 }> { fn required_name() {} }",
            ""
        ),
        (0, "Policy passed".into())
    );
    assert_eq!(
        run(
            "enum State<const Size: usize = { enum Inner { idle } 1 }> { Bad }",
            ""
        ),
        (1, "Job/src/Job.rs: invalid name Bad".into())
    );
    assert_eq!(
        run(
            "impl Fixed<{ for i in 0..2 {} 1 }> { fn bad_name() {} }",
            ""
        )
        .0,
        1
    );
}

#[test]
fn attributedLifetimeBindersAreNotTraitTargets() {
    let source = "impl<F: for<#[cfg(all())] 'a> Fn(&'a u8)> Holder<F> { fn bad_name() {} }";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
    assert_eq!(
        run(&source.replace("Holder<F>", "Reader for Holder<F>"), "").0,
        0
    );
}

#[test]
fn genericCastsDoNotIntroduceVariants() {
    for target in [
        "Int<u8, Data>",
        "types::Int<u8, Data>",
        "Int<u8, Vec<Data>>",
    ] {
        let source = format!("enum State {{ ready = 1 as {target}, idle = 100 }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(
            run(&source.replace("idle", "Bad"), ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
    }
    assert_eq!(
        run("enum State { ready = (1 as isize) << 2, Bad = 9 }", "").0,
        1
    );
}

#[test]
fn nestedHeadersKeepOuterScope() {
    for source in [
        "enum Outer<const Size: usize = { enum Inner { idle } 0 }> { Bad }",
        "enum Outer where [u8; { enum Inner { idle } 0 }]: Sized { Bad }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
    }
    for source in [
        "impl External<{ enum Inner { idle } 0 }> for Item { fn required_name() {} }",
        "impl External for [u8; { impl Helper { fn read() {} } 1 }] { fn required_name() {} }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()));
    }
    for source in [
        "impl Item<{ fn helper() { for item in 0..1 {} } 1 }> { fn bad_name() {} }",
        "impl Item where [u8; { fn helper() { for item in 0..1 {} } 1 }]: Sized { fn bad_name() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into())
        );
    }
}

#[test]
fn dynamicLifetimeBindersKeepInherentChecks() {
    for source in [
        "impl dyn for<'a> Reader<'a> { fn bad_name() {} }",
        "impl dyn for<'a> Reader<'a> { const bad_name: u8 = 0; }",
        "impl dyn for<#[cfg(all())] 'a> Reader<'a> { fn bad_name() {} }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{source}"
        );
    }
    assert_eq!(
        run(
            "impl Other for dyn for<'a> Reader<'a> { fn required_name() {} }",
            ""
        )
        .0,
        0
    );
}

#[test]
fn qualifiedExpressionsDoNotIntroduceVariants() {
    for expr in [
        "if <Item<u8, Data> as Trait>::READY { 1 } else { 0 }",
        "match <Item<u8, Data> as Trait>::VALUE { _ => 1 }",
        "if 1 < <Item<u8, Data> as Trait>::VALUE { 1 } else { 0 }",
        "if 1 < 2 { 3 } else { 0 }",
    ] {
        let source = format!("enum State {{ ready = {expr}, idle = 100 }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(
            run(&source.replace("idle", "Bad"), ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
    }
}

#[test]
fn projectedCastsKeepNestedTypeArguments() {
    for target in [
        "Int<<u8 as Owner>::Value, Data>",
        "<u8 as Owner>::Pair<u8, Data>",
    ] {
        let source = format!("enum State {{ ready = 1 as {target}, idle = 100 }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(run(&source.replace("idle", "Bad"), "").0, 1);
    }
}

#[test]
fn additionalTraitBoundsKeepInherentNames() {
    let source = "impl dyn Send + for<'a> Reader<'a> { fn bad_name() {} }";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name bad_name".into())
    );
    assert_eq!(
        run(&source.replace("impl dyn", "impl Other for dyn"), "").0,
        0
    );
}

#[test]
fn castComparisonsKeepFollowingVariantsVisible() {
    for expression in [
        "if 1 as isize <= 2 { 0 } else { 1 }",
        "match 1 as isize <= 2 { true => 0, false => 1 }",
    ] {
        let source = format!("enum State {{ ready = {expression}, Bad = 2 }}");
        assert_eq!(
            run(&source, ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
        assert_eq!(run(&source.replace("Bad", "idle"), "").0, 0);
    }
}

#[test]
fn pointerCastsProtectGenericArguments() {
    for pointer in [
        "*const Item",
        "*mut Item",
        "*const types::Item",
        "*mut ::types::Item",
        "*const *mut Item",
    ] {
        let source = format!(
            "enum State {{ ready = match 0 as {pointer}<u8, Data> {{ _ => 0 }}, idle = 2 }}"
        );
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(
            run(&source.replace("idle", "Bad"), ""),
            (1, "Job/src/Job.rs: invalid name Bad".into())
        );
    }
}

#[test]
fn pathValuesKeepComparisonAndShiftOperators() {
    for value in [
        "<Item as Trait>::VALUE",
        "Item::<u8, u8>::SIZE",
        "module::VALUE",
    ] {
        for expression in [
            format!("{value} << 2"),
            format!("if {value} < 2 {{ 0 }} else {{ 1 }}"),
        ] {
            let source = format!("enum State {{ ready = {expression}, Bad = 9 }}");
            assert_eq!(
                run(&source, ""),
                (1, "Job/src/Job.rs: invalid name Bad".into()),
                "{source}"
            );
            assert_eq!(run(&source.replace("Bad", "idle"), "").0, 0);
        }
    }
}

#[test]
fn operatorsCannotPairAcrossVariants() {
    let source = "enum State { ready = 1 << 2, Bad = 16 >> ::core::mem::size_of::<u8>() }";
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name Bad".into())
    );
    assert_eq!(run(&source.replace("Bad", "done"), "").0, 0);
}

#[test]
fn referencesPreserveCastTypeArguments() {
    for target in [
        "&Item",
        "&mut Item",
        "*const &Item",
        "&&Item",
        "&'static Item",
    ] {
        let source = format!(
            "enum State {{ ready = match value as {target}<u8, Data> {{ _ => 0 }}, idle = 2 }}"
        );
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(run(&source.replace("idle", "Bad"), "").0, 1);
    }
}

#[test]
fn completedGenericCastsReleaseOperators() {
    for source in [
        "enum State { ready = if 1 as Int<u8, Data> < 2 { 0 } else { 1 }, Bad = 2 }",
        "enum State { ready = 1 as Int<u8, Data> << 2, Bad = 9 }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name Bad".into()),
            "{source}"
        );
        assert_eq!(run(&source.replace("Bad", "idle"), "").0, 0);
    }
}

#[test]
fn functionPointerResultsKeepTypeArguments() {
    for target in [
        "fn() -> Result<u8, Data>",
        "fn(u8) -> *const Item<u8, Data>",
        "fn() -> fn() -> Result<u8, Data>",
    ] {
        let source =
            format!("enum State {{ ready = match read as {target} {{ _ => 0 }}, idle = 2 }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(run(&source.replace("idle", "Bad"), "").0, 1);
    }
}

#[test]
fn rangeAndLoopOperandsAllowQualifiedPaths() {
    for source in [
        "enum State { ready = match 0..=<Item<u8, Data> as Trait>::VALUE { _ => 0 }, idle = 2 }",
        "enum State { ready = match 0..<Item<u8, Data> as Trait>::VALUE { _ => 0 }, idle = 2 }",
        "enum State { ready = match while <Item<u8, Data> as Trait>::READY { break; } { _ => 0 }, idle = 2 }",
        "enum State { ready = match for x in <Item<u8, Data> as Trait>::VALUES { } { _ => 0 }, idle = 2 }",
    ] {
        assert_eq!(run(source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(run(&source.replace("idle", "Bad"), "").0, 1);
    }
}

fn assertDiscriminant(expression: &str) {
    let source = format!("enum State {{ ready = {expression}, idle = 2 }}");
    assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
    assert_eq!(
        run(&source.replace("idle", "Bad"), ""),
        (1, "Job/src/Job.rs: invalid name Bad".into()),
        "{source}"
    );
}

#[test]
fn patternOperandsAllowQualifiedPaths() {
    for expression in [
        "if let <Item<u8, Data> as Trait>::VALUE = 1 { 1 } else { 0 }",
        "if true && let <Item<u8, Data> as Trait>::VALUE = 0 { 0 } else { 1 }",
        "match while let <Item<u8, Data> as Trait>::VALUE = 0 { break; } { _ => 0 }",
    ] {
        assertDiscriminant(expression);
    }
}

#[test]
fn mutableBorrowsAllowQualifiedPaths() {
    for expression in [
        "*&mut <Item<u8, Data> as Trait>::VALUE",
        "match &mut <Item<u8, Data> as Trait>::Target::make() { _ => 0 }",
        "match value as &mut Item<u8, Data> { _ => 0 }",
    ] {
        assertDiscriminant(expression);
    }
}

#[test]
fn lifetimeBindersKeepTheFollowingCastType() {
    for value in [
        "value as &dyn",
        "value as *const dyn",
        "read as fn() -> &dyn",
    ] {
        assertDiscriminant(&format!(
            "match {value} for<'a> Reader<'a, Data> {{ _ => 0 }}"
        ));
    }
}

#[test]
fn closureTypesDoNotIntroduceVariants() {
    for expression in [
        "match |value: Result<u8, Data>| 0 { _ => 0 }",
        "match |value: &mut Item<u8, Data>| 0 { _ => 0 }",
        "match |value: types::Item<u8, Data>, other: Option<u8>| 0 { _ => 0 }",
        "if module::VALUE < 2 { 0 } else { 1 }",
    ] {
        assertDiscriminant(expression);
    }
}

#[test]
fn literalComparisonsKeepFollowingVariantsVisible() {
    for expression in [
        "if 'a' < 'b' { 0 } else { 1 }",
        "if true && 'a' < 'b' { 0 } else { 1 }",
        "match 'a' < 'b' { _ => 0 }",
        "match |v| 'a' < v { _ => 0 }",
        r#"match "left" < "right" { _ => 0 }"#,
        r##"match r#"left"# < r#"right"# { _ => 0 }"##,
    ] {
        assertDiscriminant(expression);
    }
}

#[test]
fn absoluteClosureTypesProtectGenericArguments() {
    for root in ["std", "core"] {
        assertDiscriminant(&format!(
            "match |value: ::{root}::result::Result<u8, Data>| 0 {{ _ => 0 }}"
        ));
    }
    assertDiscriminant("if ::core::usize::MAX < 2 { 0 } else { 1 }");
}

#[test]
fn rawBorrowsAllowQualifiedPaths() {
    for kind in ["const", "mut"] {
        assertDiscriminant(&format!(
            "match &raw {kind} <Item<u8, Data> as Owner>::VALUE.field {{ _ => 0 }}"
        ));
    }
}

#[test]
fn subpatternsAllowQualifiedPaths() {
    assertDiscriminant("if let value @ <Item<u8, Data> as Trait>::VALUE = 0 { 0 } else { 1 }");
}

#[test]
fn inferredCastTargetsReleaseOperators() {
    for expression in [
        "|value: &u8| value as *const _ < value",
        "|value: &mut u8| value as *mut _ < value",
        "|value: *const u8| 0usize as *const _ < value",
        "|p: *const u8| p as *const _ < p",
        "|p: *mut u8| p as *mut _ < p",
        "|p: &u8| p as &_ < p",
        "|p: &u8| p as &_ << 1",
    ] {
        assertDiscriminant(&format!("match {expression} {{ _ => 0 }}"));
    }
}

#[test]
fn loopPatternsAllowQualifiedPathsOutsideCasts() {
    assertDiscriminant("match for <Item<u8, Data> as Trait>::UNIT in [()] {} { _ => 0 }");
    assertDiscriminant("match value as &dyn for<'a> Reader<'a, Data> { _ => 0 }");
    assertDiscriminant("match read as for<'a> fn(&'a u8) -> Result<u8, Data> { _ => 0 }");
}

#[test]
fn workspaceIncludesOnlyRegisteredProductsAndExcludesTools() {
    let graph = [
        module("Value", Ring::entities),
        Module {
            folder: "Tools/Tool",
            ..module("Tool", Ring::tooling)
        },
        module("Reader", Ring::infrastructure),
    ];
    let valid = "[workspace]\nresolver = \"3\"\nmembers = [\"Value\", \"Reader\"]\nexclude = [\"Tools/Tool\"]";
    for body in [valid.to_string(), valid.replace('\n', "\r\n") + "\r\n"] {
        assert_eq!(Architecture::checkWorkspace(&body, &graph), Ok(()));
    }
    for invalid in [
        valid.replace("Value", "Other"),
        valid.replace("Reader", "Tool"),
        valid.replace("Tool", "Other"),
        valid.replace('3', "2"),
        format!("{valid}\n[patch.crates-io]"),
    ] {
        assert_eq!(
            Architecture::checkWorkspace(&invalid, &graph),
            Err("Cargo.toml: expected the registered workspace".into()),
            "{invalid}"
        );
    }
}

#[test]
fn toolingIsLocalAndCannotEnterProducts() {
    let [policy, syntax, entities, ..] = &Policy::Modules;
    assert!(entities.ring == Ring::entities);
    assert_eq!(entities.folder, "Entities");
    assert_eq!(entities.name, "Entities");
    let registered = &Policy::Modules[12];
    assert_eq!(
        (registered.name, registered.folder),
        ("Preferences", "Preferences")
    );
    assert!(registered.ring == Ring::domain);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[11];
    assert_eq!((registered.name, registered.folder), ("CLI", "CLI"));
    assert!(registered.ring == Ring::composition);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[10];
    assert_eq!((registered.name, registered.folder), ("Fix", "Fix"));
    assert!(registered.ring == Ring::feature);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[9];
    assert_eq!((registered.name, registered.folder), ("Check", "Check"));
    assert!(registered.ring == Ring::feature);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[8];
    assert_eq!(
        (registered.name, registered.folder),
        ("LocalFiles", "LocalFiles")
    );
    assert!(registered.ring == Ring::infrastructure);
    assert_eq!(registered.implements, &["Domain"] as &[&str]);
    let registered = &Policy::Modules[7];
    assert_eq!(
        (registered.name, registered.folder),
        ("EditSafety", "EditSafety")
    );
    assert!(registered.ring == Ring::domain);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[6];
    assert_eq!((registered.name, registered.folder), ("Rules", "Rules"));
    assert!(registered.ring == Ring::domain);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[5];
    assert_eq!((registered.name, registered.folder), ("Parser", "Parser"));
    assert!(registered.ring == Ring::domain);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[4];
    assert_eq!((registered.name, registered.folder), ("Lexer", "Lexer"));
    assert!(registered.ring == Ring::domain);
    assert_eq!(registered.implements, &[] as &[&str]);
    let registered = &Policy::Modules[3];
    assert_eq!((registered.name, registered.folder), ("Domain", "Domain"));
    assert!(registered.ring == Ring::interfaces);
    assert_eq!(registered.implements, &[] as &[&str]);
    let product = module("App", Ring::composition);
    assert!(Architecture::allows(policy, syntax));
    for (source, target) in [
        (syntax, policy),
        (entities, policy),
        (syntax, entities),
        (policy, &product),
        (&product, syntax),
        (&product, policy),
    ] {
        assert!(!Architecture::allows(source, target));
    }
    for path in ["../Syntax", "../../Tools/RustSyntax", "../Product"] {
        let body = format!(
            "[package]\nname = \"Policy\"\n[dependencies]\nRustSyntax = {{ path = \"{path}\" }}"
        );
        assert!(Architecture::dependencies(&body, policy, &Policy::Modules).is_err());
    }
}

#[test]
fn declarationsAcceptNetworkAcronymsAndRejectPrefixes() {
    for name in ["IPv4Address", "IPv6Network", "IDs", "ID"] {
        assert_eq!(run(&format!("struct {name};"), "").0, 0);
    }
    for name in ["IReader", "ParserImpl"] {
        assert_eq!(run(&format!("struct {name};"), "").0, 1);
    }
}

#[test]
fn simpleBindingsAndClosuresReportTheOffendingName() {
    for source in [
        "fn read() { let BadName = 1; }",
        "fn read() { let (ok, BadName) = (1, 2); }",
        "fn read() { let (BadName, ok) = (1, 2); }",
        "fn read() { let value = |BadName: u8| BadName; }",
        "fn read() { let value = |BadName| BadName; }",
    ] {
        assert_eq!(
            run(source, ""),
            (1, "Job/src/Job.rs: invalid name BadName".into()),
            "{source}"
        );
        assert_eq!(run(&source.replace("BadName", "goodName"), "").0, 0);
    }
}

#[test]
fn parallelChecksResolveLaterModulesAndPreserveDiagnosticOrder() {
    let graph = [module("Job", Ring::feature)];
    let mut files = vec![("Job/Cargo.toml".into(), "[package]\nname = \"Job\"".into())];
    for index in 0..65 {
        files.push((format!("Job/src/File{index}.rs"), "use crate::Item;".into()));
    }
    files[1].1 = "use Support::Item;".into();
    files[65].1 = "mod Support;".into();
    assert_eq!(audit(&files, &graph), Ok(()));
    files[64].1 = "fn bad_last() {}".into();
    assert_eq!(
        audit(&files, &graph),
        Err("Job/src/File63.rs: invalid name bad_last".into())
    );
    files[2].1 = "fn bad_first() {}".into();
    assert_eq!(
        audit(&files, &graph),
        Err("Job/src/File1.rs: invalid name bad_first".into())
    );
    files[2].1 = String::new();
    files[64].1 = String::new();
    files[65].1 = String::new();
    assert_eq!(
        audit(&files, &graph),
        Err("Job/src/File0.rs: undeclared import Support".into())
    );
}
fn audit(files: &[(String, String)], graph: &[Module]) -> Result<(), String> {
    Policy::auditWith(files, graph, &|body| Ok(body.clone()))
}

#[test]
fn localAndClosureBindingsRequireLowerCamelCase() {
    for pattern in [
        "let BadName: u8 = 1;",
        "let BadName; BadName = 1;",
        "let callback = &|BadName: u8| BadName;",
        "let callback: &dyn Fn(u8) -> u8 = &|BadName| BadName;",
        "match 1 { _ => |BadName| BadName }",
    ] {
        for (index, gap) in [" ", "/* | */", "\n", " /* => */ "].iter().enumerate() {
            let source = format!("fn read() {{ {pattern} }}")
                .replace("BadName", &format!("{gap}BadName{index}"));
            assert_eq!(
                run(&source, ""),
                (1, format!("Job/src/Job.rs: invalid name BadName{index}")),
                "{source}"
            );
            assert_eq!(
                run(&source.replace("BadName", "goodName"), ""),
                (0, "Policy passed".into())
            );
        }
    }
}

#[test]
fn constructorsInArmsAndConditionalTuplesAreNotBindings() {
    for statement in [
        "match state { | State::ready => 1, | State::idle => 2 }",
        "match state { | None | Some(_) => 0 }",
        "if let (None, value) = pair {}",
        "while let (value, None) = next() {}",
        "if true && let (None, value) = pair {}",
    ] {
        let source = format!("fn read() {{ {statement} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        assert_eq!(
            run(&format!("{source} fn bad_name() {{}}"), ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into())
        );
    }
}

#[test]
fn refutableLocalsPreserveConstructorsAndCheckOrdinaryBindings() {
    for statement in [
        "let None = value else { return; };",
        "let (None, value) = pair else { return; };",
        "let (value, None) = make((1, None)) else { return; };",
        "let None: Option<u8> = get() else { return; };",
        "let None = (if flag { a } else { b }) else { return; };",
    ] {
        let source = format!("fn read() {{ {statement} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        let bad = source.replace("let ", "let bad_name @ ");
        assert_eq!(
            run(&bad, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into()),
            "{bad}"
        );
    }
    for value in [
        "if flag { a } else { b }",
        "(if flag { a } else { b })",
        "{ let None = a else { return; }; b }",
    ] {
        let source = format!("fn read() {{ let BadName = {value}; }}");
        assert_eq!(
            run(&source, ""),
            (1, "Job/src/Job.rs: invalid name BadName".into()),
            "{source}"
        );
        assert_eq!(
            run(&source.replace("BadName", "goodName"), ""),
            (0, "Policy passed".into())
        );
    }
}

#[test]
fn closureContextsCheckModifiedAndNestedParameters() {
    for context in [
        "Item { call: BODY }",
        "|| BODY",
        "|x| BODY",
        "&mut BODY",
        "BODY",
        "Some(BODY)",
        "[BODY]",
        "{ BODY }",
        "{ BODY + 1 }",
    ] {
        for modifier in ["", "mut ", "ref ", "ref mut "] {
            for annotation in ["", ": u8"] {
                for gap in [" ", "/* | => */", "\n"] {
                    let body = format!("|{gap}{modifier}BadName{annotation}| BadName");
                    let source = format!(
                        "fn read() {{ let f = {}; }}",
                        context.replace("BODY", &body)
                    );
                    assert_eq!(
                        run(&source, ""),
                        (1, "Job/src/Job.rs: invalid name BadName".into()),
                        "{source}"
                    );
                    assert_eq!(
                        run(&source.replace("BadName", "goodName"), ""),
                        (0, "Policy passed".into()),
                        "{source}"
                    );
                }
            }
        }
    }
}

#[test]
fn guardedAndNestedAlternativesDoNotDeclareConstructors() {
    for arm in [
        "None | Some(_) if x == 1",
        "None | Some(_) if x != 1",
        "None | Some(_) if x <= 1",
        "None | Some(_) if x >= 1",
        "None | Some(_) if let Some(y) = opt",
        "First | 1..=3",
        "Idle | Ready { value: _, other: _ }",
        "None | Some(_) if check((1, 2))",
    ] {
        let source = format!("fn read() {{ match state {{ | {arm} => 0, _ => 1 }} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        let bad = source.replace("=> 0", "=> |BadName| BadName");
        assert_eq!(
            run(&bad, ""),
            (1, "Job/src/Job.rs: invalid name BadName".into()),
            "{bad}"
        );
    }
    for statement in [
        "match pair { (| None | Some(_), 0) => 1, _ => 2 }",
        "match list { [| None | Some(_)] => 1, _ => 2 }",
        "if let (| None | Some(_)) = value {}",
        "let (| None | Some(_), _) = pair else { return; };",
    ] {
        let source = format!("fn read() {{ {statement} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        let bad = source.replace("read", "bad_name");
        assert_eq!(
            run(&bad, ""),
            (1, "Job/src/Job.rs: invalid name bad_name".into())
        );
    }
}

#[test]
fn assignmentInClosureBodyDoesNotCreateAPattern() {
    for body in ["target = BadName", "target += BadName", "target == BadName"] {
        let source = format!("fn read() {{ let f = {{ |BadName| {body} }}; }}");
        assert_eq!(
            run(&source, ""),
            (1, "Job/src/Job.rs: invalid name BadName".into()),
            "{source}"
        );
        assert_eq!(
            run(&source.replace("BadName", "goodName"), ""),
            (0, "Policy passed".into())
        );
    }
}

#[test]
fn operatorsAndPatternBarsDoNotDeclareOperands() {
    for expression in [
        "a || Flag || b",
        "(a || Flag, 0)",
        "match x { _ => a || Flag, }",
        "let result = { 1 } | Mask | 8",
        "let result = if a { 1 } else { 2 } | Mask | 8",
        "let result = match x { _ => 0 } | Mask | 8",
        "match s { Ready { .. } | Idle | Done => 0 }",
        "matches!(s, Ready { .. } | Idle | Done)",
        "if let Ready { .. } | Idle | Done = s {}",
        "match s { Some(1) => {} | None | Some(_) => {} }",
        "match item { Item { field: | None | Some(_) } => 0 }",
        "match item { Item { field: | None, .. } => 0 }",
        "match item { (| None, _) => 0 }",
        "match item { [| None, _] => 0 }",
        "matches!(state, | None | Some(_))",
        "matches!(item, Item { field: | None, .. })",
        "for (| None | Some(_), x) in items {}",
        "let (| None | Some(_)): State = state",
        "if let (| None, _) = pair {}",
        "let Item { field: | None, .. } = item else { return; }",
    ] {
        for gap in [" ", "/* => */", "\n"] {
            let source = format!(
                "fn read() {{ {}; }}",
                expression.replace(" |", &format!("{gap}|"))
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            let bad = source.replace("read", "bad_name");
            assert_eq!(
                run(&bad, ""),
                (1, "Job/src/Job.rs: invalid name bad_name".into())
            );
        }
    }
}

#[test]
fn guardsAndAssignmentTargetsKeepClosureBindings() {
    for context in [
        "match x { v if list.iter().any(BODY) => 1, _ => 0 }",
        "match x { v if (BODY)(v) => 1, _ => 0 }",
        "if list.iter().any(BODY) {} list[0] = 1",
        "list[apply(BODY)] = 1",
        "match x { 0 => { useIt(BODY); } 1 => {} _ => {} }",
        "matches!(state, Some(x) if test(BODY))",
        "list[v.iter().filter(BODY).count()] = 1",
        "*slot(&BODY) = 1",
        "let f = |x, y| BODY",
        "let f = |x: u8| BODY",
        "let f = || BODY",
        "let f = Item { call: BODY }",
    ] {
        for modifier in ["", "mut ", "ref ", "ref mut "] {
            for ending in ["| BadName", ", y| BadName"] {
                let body = format!("|{modifier}BadName{ending}");
                let source = format!("fn read() {{ {}; }}", context.replace("BODY", &body));
                assert_eq!(
                    run(&source, ""),
                    (1, "Job/src/Job.rs: invalid name BadName".into()),
                    "{source}"
                );
                assert_eq!(
                    run(&source.replace("BadName", "goodName"), ""),
                    (0, "Policy passed".into()),
                    "{source}"
                );
            }
        }
    }
}

fn checkClosurePair(source: &str) {
    assert_eq!(
        run(source, ""),
        (1, "Job/src/Job.rs: invalid name BadName".into()),
        "{source}"
    );
    assert_eq!(
        run(&source.replace("BadName", "goodName"), ""),
        (0, "Policy passed".into()),
        "{source}"
    );
}

#[test]
fn traitTargetsDoNotCaptureMethodOrLaterClosureParameters() {
    for target in ["(u8, u8)", "[u8; 4]", "Wrap", "Wrap<(u8, u8)>"] {
        for statement in [
            "fn go(&self) { t(|BadName| BadName == 1); }",
            "fn go(&self) {} } fn other() { t(|BadName| BadName == 1);",
        ] {
            checkClosurePair(&format!("impl Rd for {target} {{ {statement} }}"));
        }
    }
    checkClosurePair("fn read<T: for<'a> Fn(&'a u8)>(t: T) { useIt(|BadName| BadName); }");
}

#[test]
fn groupedParameterPatternsAreNotClosureOpeners() {
    for pattern in [
        "Item { field: | None | Some(_) }",
        "Wrap(| None | Some(_))",
        "x @ (| None | Some(_))",
        "&(| None | Some(_))",
        "(| None | Some(_))",
    ] {
        for template in [
            "fn read() { for PAT in items {} }",
            "fn read(PAT: State) {}",
            "fn read<T>(PAT: State) {}",
            "fn read() { let f = |PAT: State| 0; }",
        ] {
            let source = template.replace("PAT", pattern);
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!(
                "{source} fn after() {{ useIt(|BadName| BadName); }}"
            ));
        }
    }
}

#[test]
fn nestedClosuresStartAfterCompleteParameterGroups() {
    for parameter in [
        "a: [u8; 4]",
        "a: [u8; { 1 }]",
        "(Ok(v) | Err(v)): Result<u8, u8>",
        "a: Wrap<{ 1 }>",
        "a: &dyn Iterator<Item = u8>",
        "a: ([u8; 2], [u8; 4])",
    ] {
        for annotation in ["", ": u8"] {
            checkClosurePair(&format!(
                "fn read() {{ let f = |{parameter}| |BadName{annotation}| BadName; }}"
            ));
        }
    }
}

#[test]
fn blockArmsKeepTheirClosuresSeparateFromFollowingPatterns() {
    for block in [
        "{ BODY }",
        "unsafe { BODY }",
        "loop { BODY break; }",
        "for x in xs { BODY }",
        "while flag { BODY }",
        "match y { _ => { BODY } }",
        "'a: { BODY }",
        "if flag { BODY }",
        "if flag {} else { BODY }",
        "if let Item { value: 1 } = y { BODY }",
        "while let Item { value: 1 } = next() { BODY }",
        "for Item { value } in items { BODY }",
        "if { true } { BODY }",
        "if let Item { value } = y { BODY } else {}",
        "match (Item { value: 1 }) { _ => { BODY } }",
    ] {
        for next in [
            "1",
            "(| None | Some(_))",
            "Item { field: | None | Some(_) }",
        ] {
            for separator in ["", ","] {
                let arm = block.replace("BODY", "t(|BadName| BadName);");
                checkClosurePair(&format!(
                    "fn read() {{ match x {{ 0 => {arm}{separator} {next} => {{}} }} }}"
                ));
            }
        }
    }
}

#[test]
fn genericCommasDoNotStartPatterns() {
    for arguments in [
        "u8, u8",
        "Result<Vec<u8>, u8>",
        "fn() -> (u8, u8), u8",
        "Wrap<{ 1 < 2 }>, u8",
    ] {
        for gap in ["", " /* , */ ", "\n"] {
            let call = format!("g::{gap}<{arguments}>(x)");
            checkClosurePair(&format!(
                "fn read() {{ match o {{ Some(x) if {call} && h(|BadName| BadName == 1) => 1, _ => 0 }} }}"
            ));
            checkClosurePair(&format!(
                "fn read() {{ matches!({call}.map(|BadName| BadName), | None | Some(_)); }}"
            ));
        }
    }
}

#[test]
fn returnArrowsDoNotCloseFunctionBounds() {
    for result in ["(u8, u8)", "()", "fn() -> (u8, u8)", "[u8; 2]"] {
        let source = format!("fn read<F: Fn() -> {result}>(f: F, (| None | Some(_)): State) {{}}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&format!(
            "{source} fn after() {{ useIt(|BadName| BadName); }}"
        ));
    }
}

#[test]
fn rangeAndStructAlternativesPreservePatternBars() {
    for pattern in [
        "1..=3 | (| None | Some(_))",
        "1..=3 | Item { field: | None | Some(_) }",
        "Item { field: | None | Some(_) } | Item { field: _ }",
    ] {
        for context in [
            "if let PAT = x {}",
            "while let PAT = next() {}",
            "for PAT in items {}",
        ] {
            let source = format!("fn read() {{ {} }}", context.replace("PAT", pattern));
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!(
                "{source} fn after() {{ useIt(|BadName| BadName); }}"
            ));
        }
    }
}

#[test]
fn typeAnnotationsKeepConstantExpressionClosuresVisible() {
    for context in [
        "fn read() { let x: TYPE = [0]; }",
        "fn read(a: TYPE) {}",
        "fn read() { let f = |a: TYPE| a; }",
    ] {
        for annotation in [
            "[u8; { let f = |BadName| BadName; 1 }]",
            "Wrap<{ let f = |BadName| BadName; 1 }>",
            "ty!(|BadName: u8| BadName)",
        ] {
            checkClosurePair(&context.replace("TYPE", annotation));
        }
    }
}

#[test]
fn qualifiedPatternsPreserveGroupedAlternatives() {
    for pattern in [
        "Option::Some(| None | Some(_))",
        "State::Ready { field: | None | Some(_) }",
        "(Mod::A..=Mod::B | (| None | Some(_)))",
    ] {
        for template in [
            "fn read() { if let PAT = x {} }",
            "fn read() { for PAT in items {} }",
            "fn read(PAT: State) {}",
            "fn read() { let f = |PAT: State| 0; }",
            "fn read() { let PAT = x else { return; }; }",
        ] {
            let source = template.replace("PAT", pattern);
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!(
                "{source} fn after() {{ useIt(|BadName| BadName); }}"
            ));
        }
    }
}

#[test]
fn qualifiedPathsAndCastsKeepClosuresVisible() {
    for call in [
        "<HashMap<u8, u8>>::new()",
        "<Foo<u8, u8> as Bar>::get()",
        "x as *const Pair<u8, u8> == p",
        "x as Mod::Pair<u8, u8> == p",
        "<u8 as Trait<u8, u8>>::get()",
        "x < y",
        "(x as usize) < y",
    ] {
        for gap in ["", " /* , */ ", "\n"] {
            let expr = call.replace(",", &format!(",{gap}"));
            checkClosurePair(&format!(
                "fn read() {{ match o {{ Some(x) if {expr} && h(|BadName| BadName) => 1, _ => 0 }} }}"
            ));
            checkClosurePair(&format!(
                "fn read() {{ matches!({expr} && h(|BadName| BadName), | None | Some(_)); }}"
            ));
        }
    }
}

#[test]
fn precedingBlocksEndBeforeCurrentPatternsAndGuards() {
    for separator in ["", ","] {
        for guard in ["unsafe { a() } &&", "g::<{ 1 }>() &&", "{ a() } ||", ""] {
            for pattern in [
                "Some(x)",
                "Item { field: | None | Some(_) } | Item { field: _ }",
            ] {
                checkClosurePair(&format!(
                    "fn read() {{ match x {{ 0 => {{}}{separator} {pattern} if {guard} h(|BadName| BadName) => {{}} }} }}"
                ));
            }
        }
    }
}

#[test]
fn lifetimeBindersDoNotCaptureFollowingLoops() {
    for parameter in ["for<'a> fn(&'a u8)", "for<'a, 'b> fn(&'a u8, &'b u8)"] {
        for annotation in ["", ": u8"] {
            checkClosurePair(&format!(
                "fn read() {{ let f = |a: {parameter}| |BadName{annotation}| for x in 0..1 {{}}; }}"
            ));
        }
    }
}

#[test]
fn referenceAndFunctionCastsPreserveGuardClosures() {
    for target in [
        "&Pair<u8, u8>",
        "&mut Pair<u8, u8>",
        "&dyn Trait<u8, u8>",
        "fn() -> Result<u8, u8>",
        "unsafe fn(u8) -> Pair<u8, u8>",
        "*const <T as Trait>::Pair<u8, u8>",
    ] {
        for context in [
            "match o { Some(x) if EXPR => 1, _ => 0 }",
            "matches!(EXPR, | true | false)",
        ] {
            let expr = format!("x as {target} == p && h(|BadName| BadName)");
            checkClosurePair(&format!(
                "fn read() {{ {} }}",
                context.replace("EXPR", &expr)
            ));
        }
    }
}

#[test]
fn comparisonsDoNotConsumePatternSeparators() {
    for comparison in ["x as usize <= y", "a < b", "a <= b", "a < b && c < d"] {
        for guard in ["true", "c > ::core::primitive::usize::MAX"] {
            let source = format!(
                "fn read() {{ matches!(if {comparison} {{ Some(1) }} else {{ None }}, (| None | Some(_)) if {guard}) }}"
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&source.replace("matches!(", "useIt(|BadName| BadName); matches!("));
        }
    }
}

#[test]
fn headerExpressionsKeepClosuresInsideTheirOwnArm() {
    for header in [
        "if unsafe { a() } && flag",
        "while { flag } || done",
        "match { x } + 1",
        "if { x } as u8 != y",
        "if { x } < y",
        "if x > { y }",
        "if x == { y }",
        "if flag && unsafe { a() }",
        "if let Item { x } | Item { y: x } = value",
        "if { get() }.ok()",
        "if { get() }?",
        "if g::<{ 1 }>()",
        "if a && { flag }",
        "if let Item { x } = item && x > { 1 }",
        "if let Some(x) = { get() }",
    ] {
        for separator in ["", ","] {
            let body = if header.starts_with("match") {
                "{ _ => { h(|BadName| BadName); } }"
            } else {
                "{ h(|BadName| BadName); }"
            };
            checkClosurePair(&format!(
                "fn read() {{ match o {{ 0 => {header} {body}{separator} _ => {{}} }} }}"
            ));
        }
    }
    for keyword in ["if", "while", "match"] {
        let body = if keyword == "match" {
            "{ _ => {} }"
        } else {
            "{}"
        };
        checkClosurePair(&format!(
            "fn read() {{ match o {{ 0 => {keyword} unsafe {{ a() }} && h(|BadName| BadName) {body} _ => {{}} }} }}"
        ));
    }
}

#[test]
fn rangeAfterBlockDoesNotExtendItsBody() {
    for block in ["{}", "if flag {}", "match x { _ => {} }"] {
        for range in ["..=5", "..5"] {
            let source = format!(
                "fn read() {{ match x {{ 0 => {block} {range} | (| A | 7) => {{}} _ => {{}} }} }}"
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&source.replace("| 7) =>", "| 7) if h(|BadName| BadName) =>"));
        }
    }
}

#[test]
fn pointerTypesKeepConstantClosuresVisible() {
    for ty in [
        "[u8; { let g = |BadName: u8| BadName; 1 }]",
        "Wrap<{ let g = |BadName: u8| BadName; 1 }>",
        "ty!(|BadName: u8| BadName)",
    ] {
        for prefix in ["fn", "unsafe fn", "extern \"C\" fn"] {
            checkClosurePair(&format!("fn read(f: {prefix}({ty})) {{}}"));
        }
    }
}

#[test]
fn completedCastsAndComparisonsKeepPatternSeparators() {
    for expression in [
        "i as usize * n < m",
        "i as usize & n < m",
        "i as bool && n < m",
        "p as *const _ < p",
        "&x as &_ < &y",
        "a as [u8; 2] < b",
        "p as *const () < q",
        "p as *const Pair<u8, u8> < q",
        "x < y && c < d",
        "x << 1 == 0",
    ] {
        for gap in [" ", " /* < */ ", "\n"] {
            let condition = expression.replace(' ', gap);
            let pattern = "(| None | Some(_)) if e > 0 && f > ::core::primitive::usize::MAX";
            for source in [
                format!(
                    "fn read() {{ matches!(if {condition} {{ Some(1) }} else {{ None }}, {pattern}) }}"
                ),
                format!(
                    "fn read() {{ match o {{ 0 => {condition}, {pattern} => true, _ => false }} }}"
                ),
            ] {
                assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            }
            checkClosurePair(&format!(
                "fn read() {{ match o {{ 0 => 1 == {{ 1 }} && h(|BadName| BadName) && {condition}, {pattern} => true, _ => false }} }}"
            ));
        }
    }
}

#[test]
fn nestedHeaderBlocksKeepTheirOuterArmBody() {
    for header in [
        "if match x { _ => true }",
        "if x == match y { _ => 1 }",
        "while let Some(z) = match y { _ => None }",
        "match match x { _ => 1 }",
        "match &mut { x }",
        "for z in &mut { x }",
        "if loop { break true }",
        "if if a { b } else { c }",
        "if if a { b } else if d { e } else { c }",
        "if flag || return { () }",
        "if g::<u8, { 1 }>()",
        "while g::<u8, { 1 }>()",
        "match g::<u8, { 1 }>()",
        "if let Some(x) = g::<u8, { 1 }>()",
        "if <Item<u8, { 1 }> as Trait>::READY",
    ] {
        for separator in ["", ","] {
            let body = if header.starts_with("match") {
                "{ _ => { h(|BadName| BadName); } }"
            } else {
                "{ h(|BadName| BadName); }"
            };
            checkClosurePair(&format!(
                "fn read() {{ match o {{ 0 => {header} {body}{separator} (| None | Some(_)) => {{}} }} }}"
            ));
        }
    }
    for depth in 1..=64 {
        let condition = format!(
            "{}true{}",
            "match ".repeat(depth),
            " { _ => true }".repeat(depth)
        );
        checkClosurePair(&format!(
            "fn read() {{ match o {{ 0 => if {condition} {{ h(|BadName| BadName); }} _ => {{}} }} }}"
        ));
    }
}

#[test]
fn qualifiedOperandsPreserveClosuresAfterComparisonsAndRanges() {
    for operator in ["<", "<<", "..", "..="] {
        for gap in [" ", " /* < */ ", "\n"] {
            let expr = format!("v {operator}{gap}<Item<u8, {{ 1 }}> as Trait>::VALUE");
            for template in [
                "match o { v if EXPR && h(|BadName| BadName) => {} _ => {} }",
                "matches!(EXPR && h(|BadName| BadName), true)",
                "match o { 0 => if EXPR { h(|BadName| BadName); } _ => {} }",
            ] {
                checkClosurePair(&format!(
                    "fn read() {{ {} }}",
                    template.replace("EXPR", &expr)
                ));
            }
        }
    }
}

#[test]
fn callableTraitReturnsDoNotSplitGuards() {
    for capability in ["Fn", "FnMut", "FnOnce", "core::ops::Fn"] {
        for context in ["match o { _ if EXPR => 1, _ => 0 }", "matches!(EXPR, true)"] {
            let expr = format!(
                "x as *const dyn {capability}(u8) -> Result<u8, u8> == y && h(|BadName| BadName)"
            );
            checkClosurePair(&format!(
                "fn read() {{ {} }}",
                context.replace("EXPR", &expr)
            ));
        }
    }
}

#[test]
fn controlFlowHeadersStopAtTheActualBody() {
    for header in [
        "match x as *const Option<u8>",
        "for _ in x as &mut Option<u8>",
        "match g as for<'a> fn(&'a u8)",
        "if done || break",
        "if p as *const Buf<u8, { 1 }> == q",
        "if &raw const { s }.field != p",
        "if &raw mut { s }.field != p",
        "match || -> u8 { 1 }",
        "match |x: u8| -> Result<u8, ()> { Ok(x) }",
        "if flag || return { () }",
        "if raw",
        "if g as fn() -> bool == f",
    ] {
        for separator in ["", ","] {
            let body = if header.starts_with("match") {
                "{ _ => { h(|BadName| BadName); } }"
            } else {
                "{ h(|BadName| BadName); }"
            };
            let source = format!(
                "fn read() {{ loop {{ match o {{ 0 => {header} {body}{separator} (| None | Some(_)) => {{}} }} }} }}"
            );
            assert_eq!(
                run(&source.replace("BadName", "goodName"), ""),
                (0, "Policy passed".into()),
                "{source}"
            );
            checkClosurePair(&source);
        }
    }
}

#[test]
fn borrowedAndBoundQualifiedPathsKeepGuardClosuresVisible() {
    for prefix in ["&mut ", "&raw const ", "&raw mut ", "let ", "let v @ "] {
        for gap in [" ", " /* , */ ", "\n"] {
            let path = format!("{prefix}{gap}<Item<u8, u8> as Trait>::VALUE");
            let condition = if prefix.starts_with("let") {
                format!("{path} = x")
            } else {
                format!("{path} == p")
            };
            checkClosurePair(&format!(
                "fn read() {{ match o {{ Some(x) if {condition} && h(|BadName| BadName) => 1, _ => 0 }} }}"
            ));
            if !prefix.starts_with("let") {
                checkClosurePair(&format!(
                    "fn read() {{ matches!({condition} && h(|BadName| BadName), true) }}"
                ));
                checkClosurePair(&format!(
                    "fn read() {{ match o {{ 0 => if {} {{ h(|BadName| BadName); }} _ => {{}} }} }}",
                    condition.replace(", u8", ", { 1 }")
                ));
            }
        }
    }
}

#[test]
fn callableAndMacroTypesPreserveBothArms() {
    for value in [
        "f as fn() -> !",
        "f as *const dyn Fn(u8) -> !",
        "|| -> ty! { u8 } { 1 }",
        "|| -> path::ty!(u8) { 1 }",
        "|f: for<'a> fn(&'a u8)| f",
        "|a: u8, b: u8| -> u8 { a + b }",
        "|x: Result<u8, u8>| { x }",
        "|x: Buf<u8, { 1 }>| { x }",
        "|f: for<'a, 'b> fn(&'a u8, &'b u8)| f",
    ] {
        for separator in ["", ","] {
            let source = format!(
                "fn read() {{ match o {{ Some(0) => match {value} {{ _ => {{ h(|BadName| BadName); }} }}{separator} (| None | Some(_)) => {{}} }} }}"
            );
            assert_eq!(
                run(&source.replace("BadName", "goodName"), ""),
                (0, "Policy passed".into()),
                "{source}"
            );
            checkClosurePair(&source);
        }
    }
}

#[test]
fn parameterCommasDoNotStartMacroPatterns() {
    for parameters in [
        "a, b",
        "x: Result<u8, u8>",
        "a: u8, b: u8",
        "a: (u8, u8), b",
    ] {
        checkClosurePair(&format!(
            "fn read() {{ matches!(|{parameters}| |BadName| BadName, _) }}"
        ));
    }
}

#[test]
fn constArgumentsDoNotEndLoopPatterns() {
    for args in ["{ 1 }", "u8, { 2 }", "Wrap<{ 3 }>"] {
        let source = format!(
            "fn read() {{ for Item::<{args}> {{ field: | None | Some(_) }} in items {{ h(|BadName| BadName); }} }}"
        );
        assert_eq!(
            run(&source.replace("BadName", "goodName"), ""),
            (0, "Policy passed".into()),
            "{source}"
        );
        checkClosurePair(&source);
    }
}

#[test]
fn leadingBarsCannotCaptureTheFollowingArm() {
    for first in ["| Some(1)", "| None", "| Some(1) if flag"] {
        for second in ["| None | Some(_)", "(| None | Some(_))"] {
            let source = format!(
                "fn read() {{ match state {{ {first} => 1, {second} => 2, Some(2) | Some(3) => 3 }} }}"
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&source.replace("=> 1,", "=> 0 + { 1 } + f(|BadName| BadName),"));
        }
    }
}

#[test]
fn nestedParameterCommasStayInsideTheirExpression() {
    for context in [
        "EXPR",
        "let f = |a: [u8; { EXPR; 1 }], b: u8| (a,b)",
        "match state { | Some(1) => EXPR, | Some(_) | None => false }",
    ] {
        for prefix in ["", "|| ", "|p| ", "|p: u8| |q| "] {
            let body = format!("matches!({prefix}|a: u8, b: u8| |BadName: u8| BadName, _)");
            checkClosurePair(&format!(
                "fn read() {{ {}; }}",
                context.replace("EXPR", &body)
            ));
        }
    }
}

#[test]
fn nestedParameterListsInHeadersPreserveArmBoundaries() {
    for depth in 1..=16 {
        for parameter in ["b: Buf<u8, { 1 }>", "f: for<'a> fn(&'a u8)"] {
            let prefix = "|_: u8| ".repeat(depth);
            let source = format!(
                "fn read() {{ match o {{ Some(0) => match {prefix}|{parameter}| {{ 1 }} {{ _ => {{ h(|BadName| BadName); }} }} (| None | Some(_)) => {{}} }} }}"
            );
            assert_eq!(
                run(&source.replace("BadName", "goodName"), ""),
                (0, "Policy passed".into()),
                "{source}"
            );
            checkClosurePair(&source);
        }
    }
}

#[test]
fn qualifiedLoopPatternsAreNotLifetimeBinders() {
    for path in [
        "<Item<{ 1 }> as Trait>::UNIT",
        "<Pair<u8, u8> as Trait>::UNIT",
    ] {
        let source = format!("fn read() {{ for {path} | (| None | Some(_)) in items {{}} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        for template in [
            "match o { Some(0) => for PATH in [()] {} (| None | Some(_)) => { h(|BadName| BadName); } }",
            "matches!(for PATH in [()] {} == () && h(|BadName| BadName), true)",
            "match o { Some(_) if for PATH in [()] {} == () && h(|BadName| BadName) => 1, _ => 0 }",
        ] {
            checkClosurePair(&format!(
                "fn read() {{ {} }}",
                template.replace("PATH", path)
            ));
        }
    }
}

#[test]
fn statementBlocksCanPrecedeClosureParameters() {
    for block in [
        "{}",
        "if flag { log(); }",
        "if flag {} else {}",
        "for n in v { log(); }",
        "while flag {}",
        "match x { _ => {} }",
        "unsafe {}",
        "loop { break; }",
        "if let Some(x) = value {}",
        "if flag {} if other {}",
        "if x == y {}",
        "if a != b {}",
        "if a <= b {}",
        "if let Item { value } = item {}",
        "match make::<A, B>() {}",
    ] {
        for gap in [" ", "\n", " /* | */ "] {
            for annotation in ["", ": u8"] {
                checkClosurePair(&format!(
                    "fn read() {{ {block}{gap}|BadName{annotation}| BadName }}"
                ));
            }
        }
    }
    for value in [
        "{ 1 }",
        "if flag { 1 } else { 2 }",
        "match x { _ => 1 }",
        "unsafe { 1 }",
        "Item { a: 1 }",
    ] {
        for context in [
            "let result = VALUE | Mask | 8",
            "return VALUE | Mask | 8",
            "f(VALUE | Mask | 8)",
            "let f = || VALUE | Mask | 8",
            "let n = x + VALUE | Mask | 8",
        ] {
            let source = format!("fn read() {{ {}; }}", context.replace("VALUE", value));
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        }
    }
}

#[test]
fn trailingParameterCommasDoNotConsumeMacroPatterns() {
    for params in ["a: u8,", "a, b,", "a: (u8,u8),"] {
        let source = format!("fn read() {{ matches!(|{params}| a, | None | Some(_)) }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&source.replace("| a,", "| h(|BadName| BadName),"));
    }
}

#[test]
fn breakClosuresKeepTheirOwnParameterLists() {
    for prefix in ["break", "break move", "break async move"] {
        for parameter in ["b: Buf<u8, { 1 }>", "f: for<'a> fn(&'a u8)"] {
            let source = format!(
                "fn read() {{ loop {{ match o {{ Some(0) => if done || {prefix} |{parameter}| {{ 1 }} {{ h(|BadName| BadName); }} (| None | Some(_)) => {{}} }} }} }}"
            );
            assert_eq!(
                run(&source.replace("BadName", "goodName"), ""),
                (0, "Policy passed".into()),
                "{source}"
            );
            checkClosurePair(&source);
        }
    }
}

#[test]
fn patternConstantArgumentsKeepExpressionClosuresVisible() {
    for template in [
        "fn read() { for PAT in items {} }",
        "fn read() { let PAT = item; }",
        "fn read(PAT: Item<1>) {}",
        "fn read() { let f = |PAT: Item<1>| 0; }",
        "fn read() { match item { PAT => {} } }",
        "fn read() { matches!(item, PAT); }",
    ] {
        for pattern in [
            "Item::<CONST> { field: | None | Some(_) }",
            "<Item<CONST> as Trait>::UNIT",
            "Some(Item::<u8, CONST> { field: _ })",
        ] {
            for annotation in ["", ": u8"] {
                let value = format!("{{ let f = |BadName{annotation}| BadName; 1 }}");
                checkClosurePair(&template.replace("PAT", pattern).replace("CONST", &value));
            }
        }
    }
}

#[test]
fn uninitializedAlternativesKeepConstructorNames() {
    for annotation in ["", ": Unit"] {
        let source = format!("struct Unit; fn read() {{ let (| Unit | Unit){annotation}; }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&format!("{source} fn after() {{ h(|BadName| BadName); }}"));
    }
}

#[test]
fn blockOperandsRemainValuesAcrossStatementContexts() {
    for value in [
        "{ 1 }",
        "unsafe { 1 }",
        "match { x } { _ => 1 }",
        "if unsafe { flag } { 1 } else { 2 }",
        "if { a } < { b } { 1 } else { 2 }",
        "if flag && { flag } { 1 } else { 2 }",
        "if flag { 1 } else if { flag } { 3 } else { 2 }",
    ] {
        for template in [
            "const N: u8 = VALUE | Mask | 8;",
            "#[allow(unused)] let x = VALUE | Mask | 8;",
            "#[allow(unused)] return VALUE | Mask | 8;",
            "let a = [VALUE | Mask | 8];",
            "let a = (VALUE | Mask | 8);",
            "match x { _ => VALUE | Mask | 8 }",
            "let a = VALUE | Mask | 8;",
        ] {
            let source = format!("fn read() {{ {} }}", template.replace("VALUE", value));
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!("{source} fn after() {{ h(|BadName| BadName); }}"));
        }
    }
    for block in [
        "if { 1 } | Mask | 8 != 0 {}",
        "while { 1 } | Mask | 8 != 0 { break; }",
        "match { 1 } | Mask | 8 { _ => {} }",
        "if let x = { 1 } | Mask | 8 {}",
        "match if flag { 1 } else { 2 } | Mask | 8 { _ => {} }",
        "if { 1 } | a != 0 {}",
        "if { 1 } + { 2 } == 3 {}",
        "if g::<{ 1 }>() {}",
    ] {
        checkClosurePair(&format!("fn read() {{ {block} |BadName| BadName }}"));
    }
}

#[test]
fn localItemsAndBraceMacrosEndBeforeClosures() {
    for item in [
        "fn helper() {}",
        "pub(crate) fn helper() {}",
        "pub fn helper() {}",
        "struct Inner {}",
        "enum Inner {}",
        "union Inner { value: u8 }",
        "trait Inner {}",
        "impl Inner {}",
        "mod local {}",
        "mac! {}",
        "path::mac! {}",
        "macro_rules! mac {}",
        "async fn helper() {}",
        "const {}",
        "'label: {}",
        "#[allow(unused)] if flag {}",
        "const fn helper() {}",
    ] {
        for annotation in ["", ": u8"] {
            checkClosurePair(&format!(
                "fn read() {{ {item} |BadName{annotation}| BadName }}"
            ));
        }
    }
}

#[test]
fn breakBlockValuesPreserveTheEnclosingCondition() {
    for value in [
        "unsafe { 1 }",
        "const { 1 }",
        "async { 1 }",
        "async move { 1 }",
    ] {
        checkClosurePair(&format!(
            "fn read() {{ loop {{ match x {{ 0 => if done || break {value} {{ h(|BadName| BadName); }} _ => {{}} }} }} }}"
        ));
    }
}

#[test]
fn inlineConstantPatternsKeepClosuresVisible() {
    for context in [
        "match x { PAT => 1, _ => 0 }",
        "matches!(x, PAT)",
        "if let PAT = x {}",
    ] {
        checkClosurePair(&format!(
            "fn read() {{ {}; }}",
            context.replace("PAT", "const { let f = |BadName: u8| BadName; 1 }")
        ));
    }
}

#[test]
fn qualifiedItemsEndBeforeClosures() {
    for qualifier in [
        "const unsafe",
        "extern",
        "unsafe extern \"C\"",
        "const extern \"C\"",
        "const unsafe extern \"C\"",
        "async",
        "unsafe",
        "async unsafe",
    ] {
        for visibility in ["", "pub ", "pub(crate) "] {
            checkClosurePair(&format!(
                "fn read() {{ {visibility}{qualifier} fn helper<F: for<'a> Fn(&'a u8)>() -> Buf<{{ 1 }}> {{ Buf }} |BadName| BadName }}"
            ));
        }
    }
    for item in [
        "unsafe impl Send for Item {}",
        "unsafe trait Helper: for<'a> Fn(&'a u8) {}",
        "unsafe extern \"C\" { fn helper(); }",
        "unsafe extern {}",
        "#![allow(unused)] {}",
        "#![allow(unused)] #[inline] fn helper() {}",
        "::std::thread_local! {}",
    ] {
        checkClosurePair(&format!("fn read() {{ {item} |BadName: u8| BadName }}"));
    }
}

#[test]
fn asyncBlocksBeforeBarsRemainValues() {
    for block in ["async {}", "async move {}"] {
        let source = format!("#[cfg(any())] fn read() {{ {block} | Mask | 8; }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&format!("fn read() {{ {block}; |BadName| BadName }}"));
    }
}

#[test]
fn arrayLengthsInsidePatternsKeepClosuresVisible() {
    for context in [
        "match x { PAT => {}, _ => {} }",
        "matches!(x, PAT)",
        "if let PAT = x {}",
        "for PAT in xs {}",
    ] {
        for annotation in ["", ": u8"] {
            let path =
                format!("<[u8; {{ let f = |BadName{annotation}| BadName; 1 }}] as Trait>::Value");
            checkClosurePair(&format!(
                "fn read() {{ {}; }}",
                context.replace("PAT", &path)
            ));
        }
    }
}

#[test]
fn arrayLengthSeparatorsDoNotStartStatements() {
    for template in [
        "let a = [0u8; LEN];",
        "let a = vec![0u8; LEN];",
        "let a: [u8; LEN];",
        "type Bytes = [u8; LEN];",
        "struct Buf { data: [u8; LEN] }",
        "fn helper(a: [u8; LEN]) {}",
        "fn helper() -> [u8; LEN] { todo!() }",
        "impl Tr for [u8; LEN] {}",
        "let a = [[0; 2]; LEN];",
    ] {
        for value in [
            "{ 1 }",
            "if flag { 1 } else { 2 }",
            "match x { _ => 1 }",
            "unsafe { 1 }",
        ] {
            let source = format!(
                "fn read() {{ {} }}",
                template.replace("LEN", &format!("{value} | Mask | 8"))
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!(
                "fn read() {{ {} }}",
                template.replace("LEN", "{ let n = 1; {} |BadName| BadName; n }")
            ));
        }
    }
}

#[test]
fn unaryOperatorsAndReturnsDoNotIntroduceMacros() {
    for expression in [
        "return !{ 1 }",
        "loop { break !{ 1 } | Mask | 8; }",
        "!!{ 1 }",
        "-!{ 1 }",
        "return ::core::line! {}",
        "!::core::line! {}",
        "return !::core::line! {}",
    ] {
        let source = if expression.starts_with("loop") {
            format!("fn read() {{ {expression} }}")
        } else {
            format!("fn read() {{ {expression} | Mask | 8; }}")
        };
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&format!(
            "{source} fn after() {{ ::core::line! {{}} |BadName| BadName }}"
        ));
    }
}

#[test]
fn contextualKeywordsCanBeValueOperands() {
    for name in ["union", "macro_rules"] {
        let source = format!("fn read() {{ {name} + {{ 1 }} | Mask | 8; }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&format!("fn read() {{ {name}! {{}} |BadName| BadName }}"));
    }
}

#[test]
fn compoundPatternArrayLengthsPreserveClosureParameters() {
    for template in [
        "match x { PAT => {}, _ => {} }",
        "matches!(x, PAT)",
        "if let PAT = x {}",
        "for PAT in xs {}",
    ] {
        for length in [
            "1 + BODY",
            "(BODY)",
            "if true BODY else { 1 }",
            "match x { _ => BODY }",
        ] {
            for annotation in ["", ": u8"] {
                let body = format!("{{ let f = |BadName{annotation}| BadName; 2 }}");
                let path = format!("<[u8; {}] as Trait>::Value", length.replace("BODY", &body));
                checkClosurePair(&format!(
                    "fn read() {{ {}; }}",
                    template.replace("PAT", &path)
                ));
            }
        }
    }
}

#[test]
fn rangeEndpointsKeepOperandBlocksSeparateFromBodies() {
    for endpoint in [
        "unsafe { 1 }",
        "const { 1 }",
        "async { 1 }",
        "async move { 1 }",
    ] {
        for range in ["0..", "..", "0..="] {
            for gap in [" ", "/* .. */", "\n"] {
                let value = format!("{range}{gap}{endpoint}");
                if !endpoint.starts_with("async") {
                    let source =
                        format!("fn read() {{ for x in {value} | Mask | 8 {{ log(x); }} }}");
                    assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
                }
                checkClosurePair(&format!(
                    "fn read() {{ match o {{ 0 => match {value} {{ _ => {{ h(|BadName| BadName); }} }} _ => {{}} }} }}"
                ));
            }
        }
    }
    for range in ["0..", "..", "0..unsafe { 1 }", "0..const { 1 }"] {
        let source = format!(
            "fn read() {{ match o {{ 0 => for x in {range} {{ h(|BadName| BadName); }} (| None | Some(_)) => {{}} }} }}"
        );
        assert_eq!(
            run(&source.replace("BadName", "goodName"), ""),
            (0, "Policy passed".into()),
            "{source}"
        );
        checkClosurePair(&source);
    }
}

#[test]
fn bracedMacroArgumentsKeepBlocksInValuePosition() {
    for template in [
        "matches! { VALUE, _ }",
        "vec! { VALUE }",
        "assert_eq! { VALUE, 9 }",
        "path::keep! { VALUE }",
        "vec! { 0u8; VALUE }",
        "vec!(0u8; VALUE)",
        "vec![0u8; VALUE]",
    ] {
        for block in [
            "{ 1 }",
            "if flag { 1 } else { 2 }",
            "unsafe { 1 }",
            "match x { _ => 1 }",
        ] {
            let argument = format!("{block} | Mask | 8");
            let source = format!(
                "fn read() {{ let a = {}; }}",
                template.replace("VALUE", &argument)
            );
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        }
        checkClosurePair(&format!(
            "fn read() {{ let a = {}; }}",
            template.replace("VALUE", "{ {} |BadName| BadName }")
        ));
    }
    checkClosurePair("fn read() { !{ {} |BadName| BadName }; }");
    checkClosurePair("fn read() { path::keep! {} |BadName| BadName }");
}

#[test]
fn openRangePatternsEndBeforeTheirInitializer() {
    for pattern in ["1..", "1..=9", "1..= 9"] {
        for gap in [" ", "\n", " /* ..= */ ", "// gap\n"] {
            let binding = format!("let {pattern}{gap}= n");
            for context in [
                "if BIND { log(); } h(|BadName| 8);",
                "while BIND { break; } h(|BadName| 8);",
                "if BIND { log(); } |BadName| 8",
                "match n { 0 => if BIND { log(); } 1 if n > 0 && h(|BadName| 8) => {} _ => {} }",
                "match n { 0 if BIND && h(|BadName| 8) => {} _ => {} }",
                "BIND else { return; }; h(|BadName| 8);",
            ] {
                checkClosurePair(&format!(
                    "fn read(n: u8) {{ {} }}",
                    context.replace("BIND", &binding)
                ));
            }
        }
    }
}

#[test]
fn rangeToClosuresAndPatternAlternativesStayDistinct() {
    for operator in ["..", "..="] {
        for gap in ["", " ", "\n", "/* gap */"] {
            for parameter in ["BadName", "BadName: u8", "mut BadName"] {
                checkClosurePair(&format!(
                    "fn read() {{ let a = {operator}{gap}|{parameter}| 8; }}"
                ));
            }
        }
    }
    for pattern in ["1.. | Zero | Other", "1..=9 | Zero | Other"] {
        let source = format!("fn read() {{ match n {{ {pattern} => 0, _ => 1 }} }}");
        assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
        checkClosurePair(&source.replace("=> 0", "=> h(|BadName| 8)"));
    }
}

#[test]
fn rangeClosureHeadersPreserveBodiesAndFollowingPatterns() {
    for range in ["..", "start..", "..=", "start..="] {
        for gap in ["", " /* gap */ ", "\n"] {
            for closure in ["|b: Buf<u8, { 1 }>| { 1 }", "|f: for<'a> fn(&'a u8)| f"] {
                let value = format!("{range}{gap}{closure}");
                let source = format!(
                    "fn read() {{ match o {{ Some(0) => match {value} {{ _ => {{ h(|BadName| BadName); }} }} (| None | Some(_)) => {{}} }} }}"
                );
                assert_eq!(
                    run(&source.replace("BadName", "goodName"), ""),
                    (0, "Policy passed".into()),
                    "{source}"
                );
                checkClosurePair(&source);
                checkClosurePair(&format!(
                    "fn read() {{ match {value} {{ _ => {{}} }} |BadName| BadName }}"
                ));
            }
        }
    }
}

#[test]
fn rangeAlternativesCannotCaptureOuterCommas() {
    for pattern in ["1.. | 2", "1.. /* gap */ | 2", "1..=9 | 2"] {
        for context in [
            "if let PAT = x { Some(1) } else { None }",
            "while let PAT = x { break; }",
            "for PAT in xs {}",
        ] {
            let value = context.replace("PAT", pattern);
            let source = format!("fn read() {{ matches!({value}, | None | Some(_)) }}");
            assert_eq!(run(&source, ""), (0, "Policy passed".into()), "{source}");
            checkClosurePair(&format!(
                "fn read() {{ match o {{ Some(0) => 1 + {value} + h(|BadName| BadName), | None | Some(_) => 0 }} }}"
            ));
        }
    }
}

#[test]
fn onlyTheRegisteredCommandMayExposeOneNamedBinary() {
    use Architecture::Ring;
    let command = module("CLI", Ring::composition);
    let package = "[package]\nname = \"CLI\"\nautobins = false";
    let binary = "[[bin]]\nname = \"sift\"\npath = \"src/main.rs\"";
    let manifest = format!("{package}\n{binary}");
    let check = |body: &str| Architecture::dependencies(body, &command, &Policy::Modules);
    for body in [
        &manifest,
        &manifest.replace('\n', "\r\n"),
        &manifest.replace('\n', "\n# comment\n\n  "),
    ] {
        assert!(check(body).unwrap().is_empty());
    }
    let edge = "Check = { path = \"../Check\" }";
    assert_eq!(
        check(&format!("{manifest}\n[dependencies]\n{edge}")).unwrap(),
        std::collections::BTreeSet::from(["Check"])
    );
    for body in [
        package.to_owned(),
        manifest.replace("autobins = false", ""),
        manifest.replace("autobins = false", "autobins = true"),
        manifest.replace("autobins = false", "autobins = false\nautobins = false"),
        manifest.replace("[[bin]]", "[[example]]"),
        manifest.replace("[[bin]]", "[bin]"),
        manifest.replace("[[bin]]", "[[bench]]"),
        manifest.replace("name = \"sift\"", "program = \"sift\""),
        manifest.replace("path = \"src/main.rs\"", "entry = \"src/main.rs\""),
        format!("{manifest}\n{binary}"),
        format!("{manifest}\n{edge}"),
        format!("{manifest}\nrequired-features = []"),
        format!("{manifest}\nname = \"other\""),
        format!("{package}\n[[bin]]"),
        format!("{package}\n[[bin]]\nname = \"sift\""),
        format!("{package}\n[[bin]]\npath = \"src/main.rs\"\nname = \"sift\""),
        format!("{package}\n[dependencies]\n{binary}\n{edge}"),
    ] {
        assert!(check(&body).is_err(), "{body}");
    }
    for other in [
        module("CLI", Ring::feature),
        Architecture::Module {
            folder: "Other",
            ..module("CLI", Ring::composition)
        },
        Architecture::Module {
            folder: "CLI",
            ..module("Other", Ring::composition)
        },
    ] {
        let body = manifest.replace("\"CLI\"", &format!("{:?}", other.name));
        let bare = package.replace("\"CLI\"", &format!("{:?}", other.name));
        assert!(Architecture::dependencies(&bare, &other, &Policy::Modules).is_err());
        assert!(Architecture::dependencies(&body, &other, &Policy::Modules).is_err());
        assert!(
            Architecture::dependencies(
                &body.replace("autobins = false", ""),
                &other,
                &Policy::Modules
            )
            .is_err()
        );
    }
}

#[test]
fn generatedBinaryNamesAndPathsMustMatchExactly() {
    let command = module("CLI", Architecture::Ring::composition);
    for (name, path) in [
        ("sift", "src/main.rs"),
        ("sift", "../src/main.rs"),
        ("Sift", "src/main.rs"),
    ] {
        for count in 0..=48 {
            for isName in [false, true] {
                let suffix = "x".repeat(count);
                let (program, entry) = if isName {
                    (format!("{name}{suffix}"), path.to_owned())
                } else {
                    (name.to_owned(), format!("{path}{suffix}"))
                };
                let body = format!(
                    "[package]\nname = \"CLI\"\nautobins = false\n[[bin]]\nname = \"{program}\"\npath = \"{entry}\""
                );
                let expected = count == 0 && name == "sift" && path == "src/main.rs";
                assert_eq!(
                    Architecture::dependencies(&body, &command, &Policy::Modules).is_ok(),
                    expected,
                    "{body}"
                );
            }
        }
    }
}
