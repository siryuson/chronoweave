use chronoweave::*;

struct Trade;
struct Book;
struct Timer1s;

#[module]
fn alpha(
    trade: Stream<f64, Trade>,
    book: Stream<f64, Book>,
    timer: Stream<(), Timer1s>,
) -> (Stream<f64, Trade>, Stream<f64, Timer1s>) {
    let x = lag::<3>(trade);
    let y = hold::<Trade>(book);
    let z = x + y;
    let w = window_sum::<Timer1s>(z);
    (z, w)
}

fn main() {
    let mut alpha = Alpha::new();

    let _ = alpha.on::<Trade>(1.5);
    alpha.on::<Book>(2.0);
    let _ = alpha.on::<Timer1s>(());
}
