use day_06::{
    init_tracing,
    part2::{PUZZLE_REF, process},
};

fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    init_tracing()?;
    let puzzle = common::read_input!("input.txt").parse()?;
    let output = process(puzzle, 2026, PUZZLE_REF)?;
    println!("{output}");
    Ok(())
}
