use tap::prelude::*;

#[allow(clippy::wildcard_imports)]
use day_06::*;

fn main() {
    // Run registered benchmarks.
    divan::main();
}

#[divan::bench]
fn parse(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| common::read_input!("input.txt").pipe(Ok::<_, color_eyre::Report>))
        .bench_values(|res| res.expect("file to be loaded").parse::<Puzzle>());
}

#[divan::bench]
fn part1(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| common::read_input!("input.txt").parse::<Puzzle>())
        .bench_values(|res| {
            res.expect("parsing to suceed")
                .pipe(divan::black_box)
                .pipe(|puzzle| part1::process(puzzle, 2026))
        });
}

#[divan::bench(sample_size = 100)]
fn part2(bencher: divan::Bencher) {
    bencher
        .with_inputs(|| {
            common::read_input!("input.txt")
                .parse()
                .and_then(|puzzle| PuzzleSummary::new(puzzle, 2026))
        })
        .bench_values(|res| {
            res.expect("parsing to suceed")
                .pipe(divan::black_box)
                .pipe(|summary| part2::process(summary, part2::PUZZLE_REF))
        });
}
