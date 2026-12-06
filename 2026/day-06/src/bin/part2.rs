use day_06::{
    Puzzle, PuzzleSummary, init_tracing,
    part2::{PUZZLE_REF, process},
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    init_tracing()?;
    let puzzle: Puzzle = common::read_input!("input.txt").parse()?;
    let output = process(PuzzleSummary::new(puzzle, 2026)?, PUZZLE_REF)?;
    println!("{output}");
    Ok(())
}
