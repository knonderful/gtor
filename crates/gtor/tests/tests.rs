use gtor::{generator, GeneratorItem};
use std::pin::pin;

#[generator(yield_type = u32)]
fn count_to_7() {
    for i in 1..8 {
        yield_value!(i);
    }
}

#[test]
fn test_count_to_7() {
    let expected = &[1, 2, 3, 4, 5, 6, 7];
    let actual: Vec<_> = pin!(count_to_7()).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = u32)]
fn explicit_unit_result() -> () {
    for i in 1..8 {
        yield_value!(i);
    }
}

#[test]
fn test_explicit_unit_result() {
    let expected = &[1, 2, 3, 4, 5, 6, 7];
    let actual: Vec<_> = pin!(explicit_unit_result()).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = u32)]
fn with_result() -> String {
    for i in 1..8 {
        yield_value!(i);
    }
    "All done.".to_string()
}

#[test]
fn test_with_result() {
    let expected = &[
        GeneratorItem::Yield(1),
        GeneratorItem::Yield(2),
        GeneratorItem::Yield(3),
        GeneratorItem::Yield(4),
        GeneratorItem::Yield(5),
        GeneratorItem::Yield(6),
        GeneratorItem::Yield(7),
        GeneratorItem::Return("All done.".to_string()),
    ];
    let actual: Vec<_> = pin!(with_result()).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = u32)]
fn only_result() -> String {
    "All done.".to_string()
}

#[test]
fn test_only_result() {
    let expected = &[GeneratorItem::Return("All done.".to_string())];
    let actual: Vec<_> = pin!(only_result()).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = ())]
fn yield_unit() {
    for _ in 1..8 {
        yield_value!(());
    }
}

#[test]
fn test_yield_unit() {
    let expected = &[(), (), (), (), (), (), ()];
    let actual: Vec<_> = pin!(yield_unit()).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = String)]
fn generic_types<S: Into<String>, I>(s: S, iter: I)
where
    I: Iterator<Item = usize>,
{
    let string = s.into();
    for i in iter {
        yield_value!(format!("{string} has {i}"));
    }
}

#[test]
fn test_generic_types() {
    let expected = &[
        "IWBTG has 10",
        "IWBTG has 20",
        "IWBTG has 11",
        "IWBTG has 21",
        "IWBTG has 9000",
    ];
    let iter = vec![10, 20, 11, 21, 9000];
    let actual: Vec<_> = pin!(generic_types("IWBTG", iter.into_iter())).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = &'a str)]
fn generic_lifetimes<'a, 'b>(sentence: &'a str, separator: &'b str) -> &'b str {
    for word in sentence.split(separator) {
        yield_value!(word);
    }

    &separator[0..1]
}

#[test]
fn test_generic_lifetimes() {
    let expected = &[
        GeneratorItem::Yield("And"),
        GeneratorItem::Yield("there"),
        GeneratorItem::Yield("we"),
        GeneratorItem::Yield("were"),
        GeneratorItem::Return("."),
    ];
    let actual: Vec<_> = pin!(generic_lifetimes("And. there. we. were", ". ")).collect();
    assert_eq!(expected, actual.as_slice());
}

#[generator(yield_type = &'a str)]
fn generic_types_and_lifetimes<'a, 'b, S: AsRef<str>>(sentence: S, separator: &'b str) -> &'b str {
    let sentence = sentence.as_ref();
    for word in sentence.split(separator) {
        yield_value!(word);
    }

    &separator[0..1]
}

#[test]
fn test_generic_types_and_lifetimes() {
    let expected = &[
        GeneratorItem::Yield("And"),
        GeneratorItem::Yield("there"),
        GeneratorItem::Yield("we"),
        GeneratorItem::Yield("were"),
        GeneratorItem::Return("."),
    ];
    let actual: Vec<_> = pin!(generic_types_and_lifetimes("And. there. we. were", ". ")).collect();
    assert_eq!(expected, actual.as_slice());
}

#[test]
fn macro_probes() {
    let t = trybuild::TestCases::new();
    t.compile_fail("tests/macro_probes/generator_on_async_fn.rs");
    t.compile_fail("tests/macro_probes/generator_on_const_fn.rs");
    t.compile_fail("tests/macro_probes/generator_on_extern_fn.rs");
    t.compile_fail("tests/macro_probes/generator_on_unsafe_fn.rs");
    t.compile_fail("tests/macro_probes/elided_yield_lifetime.rs");
}
