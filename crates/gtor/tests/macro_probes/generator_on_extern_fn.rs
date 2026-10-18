use gtor::generator;

#[generator(yield_type = u32)]
extern "C" fn async_count_to_7() {
    for i in 1..8 {
        yield_value!(i);
    }
}

fn main() {}