use gtor::generator;

// NOTE: This can technically be supported, but it is inconsistent with the requirement of explicit
//       lifetimes in other places, so it is better to disallow it entirely.
#[generator(yield_type = &str)]
fn generic_lifetimes_yield_elided<'a>(sentence: &'a str) {
    for word in sentence.split(" ") {
        yield_value!(word);
    }
}

fn main() {}