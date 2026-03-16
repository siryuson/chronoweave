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
