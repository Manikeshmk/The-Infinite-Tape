mod interpreter;
mod renderer;
mod universe;
mod input;

use clap::Parser;
use crossterm::{
    execute,
    terminal::{enable_raw_mode, disable_raw_mode, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io;
use std::fs;

#[derive(Parser, Debug)]
#[command(
    name = "The Infinite Tape",
    about = "An infinite procedural ASCII universe generator powered by Brainfuck",
    version = "0.1.0"
)]
struct Args {
    #[arg(short, long, default_value = "explore")]
    mode: String,

    #[arg(short, long, help = "Path to Brainfuck program to execute")]
    program: Option<String>,

    #[arg(short, long, help = "Universe seed for deterministic generation")]
    seed: Option<u64>,

    #[arg(short, long, help = "Enable debug mode")]
    debug: bool,

    #[arg(short, long, help = "Enable slow-motion execution")]
    slow_motion: bool,
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    match args.mode.as_str() {
        "explore" => run_explorer(args).await?,
        "debug" => run_debug_mode(args).await?,
        "run" => run_brainfuck_program(args).await?,
        "benchmark" => run_benchmark(args).await?,
        "tutorial" => run_tutorial().await?,
        _ => {
            println!("Unknown mode: {}. Available modes: explore, debug, run, benchmark, tutorial", args.mode);
        }
    }

    Ok(())
}

async fn run_explorer(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;

    let seed = args.seed.unwrap_or(42);
    let mut universe = universe::Universe::new(seed);
    let mut renderer = renderer::Renderer::new();
    let mut input_handler = input::InputHandler::new();

    let result = universe_loop(&mut universe, &mut renderer, &mut input_handler).await;

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;

    result
}

async fn universe_loop(
    universe: &mut universe::Universe,
    renderer: &mut renderer::Renderer,
    input: &mut input::InputHandler,
) -> Result<(), Box<dyn std::error::Error>> {
    loop {
        renderer.render(universe)?;

        if let Some(key) = input.poll_key()? {
            if !universe.handle_input(key)? {
                break;
            }
        }

        universe.update().await?;
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
    }

    Ok(())
}

async fn run_debug_mode(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let program_path = args.program.unwrap_or_else(|| "brainfuck/stars.bf".to_string());
    let program = fs::read_to_string(&program_path)?;

    let mut stdout = io::stdout();
    enable_raw_mode()?;
    execute!(stdout, EnterAlternateScreen)?;

    let mut interpreter = interpreter::BrainfuckInterpreter::new(&program);
    let mut renderer = renderer::Renderer::new();

    if args.slow_motion {
        interpreter.enable_slow_motion_mode();
    }

    let result = debug_loop(&mut interpreter, &mut renderer).await;

    execute!(stdout, LeaveAlternateScreen)?;
    disable_raw_mode()?;

    result
}

async fn debug_loop(
    interpreter: &mut interpreter::BrainfuckInterpreter,
    renderer: &mut renderer::Renderer,
) -> Result<(), Box<dyn std::error::Error>> {
    while !interpreter.is_finished() {
        renderer.render_debug_state(interpreter)?;
        interpreter.step().await?;
        tokio::time::sleep(std::time::Duration::from_millis(100)).await;
    }

    renderer.render_debug_state(interpreter)?;
    println!("\n\nProgram execution completed.");
    println!("Instructions executed: {}", interpreter.instruction_count());
    println!("Memory used: {}", interpreter.memory_usage());

    Ok(())
}

async fn run_brainfuck_program(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let program_path = args.program.ok_or("--program is required for run mode")?;
    let program = fs::read_to_string(&program_path)?;

    let mut interpreter = interpreter::BrainfuckInterpreter::new(&program);
    interpreter.execute()?;

    println!("{}", interpreter.get_output());
    Ok(())
}

async fn run_benchmark(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    println!("╔════════════════════════════════════════╗");
    println!("║   The Infinite Tape - Benchmark       ║");
    println!("╚════════════════════════════════════════╝\n");

    let programs = vec![
        ("stars", "brainfuck/stars.bf"),
        ("galaxies", "brainfuck/galaxies.bf"),
        ("terrain", "brainfuck/terrain.bf"),
    ];

    for (name, path) in programs {
        if let Ok(program) = fs::read_to_string(path) {
            print!("Benchmarking {}... ", name);
            let start = std::time::Instant::now();
            let mut interpreter = interpreter::BrainfuckInterpreter::new(&program);
            interpreter.execute()?;
            let duration = start.elapsed();

            println!(
                "✓ {} instructions in {:.2}ms (Output: {} chars)",
                interpreter.instruction_count(),
                duration.as_secs_f64() * 1000.0,
                interpreter.get_output().len()
            );
        }
    }

    Ok(())
}

async fn run_tutorial() -> Result<(), Box<dyn std::error::Error>> {
    println!("╔════════════════════════════════════════════════════════════╗");
    println!("║  Welcome to The Infinite Tape - Brainfuck Universe         ║");
    println!("╚════════════════════════════════════════════════════════════╝\n");

    println!("📖 BRAINFUCK BASICS\n");
    println!("Brainfuck uses only 8 symbols to create Turing-complete programs:\n");
    println!("  >  Move pointer right");
    println!("  <  Move pointer left");
    println!("  +  Increment memory cell");
    println!("  -  Decrement memory cell");
    println!("  .  Output current cell as ASCII");
    println!("  ,  Read input character");
    println!("  [  Jump forward if cell is 0");
    println!("  ]  Jump back if cell is not 0\n");

    println!("🎯 HELLO WORLD EXAMPLE\n");
    let hello_world = include_str!("../brainfuck/hello.bf");
    println!("{}\n", hello_world);

    println!("🌌 UNIVERSE GENERATION\n");
    println!("The Infinite Tape generates cosmic phenomena using Brainfuck:");
    println!("  • Starfield generation with density simulation");
    println!("  • Galaxy spiral patterns from mathematical sequences");
    println!("  • Procedural terrain using cellular automata");
    println!("  • Nebula clouds from Perlin noise");
    println!("  • Animated cosmic events\n");

    println!("⌨️  CONTROLS\n");
    println!("  W/A/S/D  - Navigate through space");
    println!("  Q/E      - Zoom in/out");
    println!("  Space    - Toggle pause");
    println!("  D        - Debug mode");
    println!("  R        - Reset universe");
    println!("  ESC      - Exit\n");

    println!("▶️  GET STARTED\n");
    println!("Run exploration mode:");
    println!("  infinite-tape --mode explore --seed 12345\n");

    Ok(())
}
