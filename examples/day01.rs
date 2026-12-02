use advent2026::processor::Processor;

fn main() {
    let containers = [
        57, 57, 55, 57, 76, 78, 57, 45, 43, 78, 43, 76, 43, 78, 57, 45, 57, 76, 43, 43, 76,
    ];
    let containers_slice: &[usize] = &containers;

    let top_x = Processor::from(containers_slice).top_x(3);
}
