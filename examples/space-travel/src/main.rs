//! # Space Travel: A Rust Tribute to Ken Thompson's Unix Genesis
//! 
//! This is a modern Rust implementation inspired by Ken Thompson's legendary
//! "Space Travel" game from 1969 - the very game that motivated the creation
//! of Unix itself when they wanted to port it from the expensive PDP-7!
//!
//! ## Historical Context
//! 
//! Ken Thompson's "Space Travel" was a space simulation game written for the
//! PDP-7 at Bell Labs. The game simulated the solar system with realistic
//! orbital mechanics, allowing players to pilot a spacecraft through the
//! gravitational fields of planets and the sun.
//!
//! ## The Unix Connection
//! 
//! The desire to port this game to cheaper hardware (and the frustration with
//! the expensive PDP-7 time-sharing costs) directly led Thompson and Ritchie
//! to develop Unix. In a very real sense, Unix exists because of a video game!
//!
//! ## Our 2025 Rust Version
//! 
//! This implementation honors the original while showcasing modern Rust:
//! - Real Newtonian physics simulation
//! - Memory-safe systems programming
//! - Concurrent rendering and physics
//! - Terminal-based graphics (like the original)
//! - Benchmarked performance optimizations

use clap::Parser;
use space_travel_tribute::game::{run_game, GameArgs};
use std::io;

#[derive(Parser)]
#[command(name = "space-travel")]
#[command(about = "A Rust tribute to Ken Thompson's Space Travel - the game that inspired Unix")]
struct Args {
    /// Enable physics debugging output
    #[arg(short, long)]
    debug: bool,
    
    /// Simulation time step (smaller = more accurate, slower)
    #[arg(short, long, default_value = "0.01")]
    timestep: f64,
    
    /// Starting fuel amount
    #[arg(short, long, default_value = "1000.0")]
    fuel: f64,
    
    /// Difficulty level (affects gravity strength)
    #[arg(long, default_value = "normal")]
    difficulty: String,
}

impl From<Args> for GameArgs {
    fn from(args: Args) -> Self {
        Self {
            debug: args.debug,
            timestep: args.timestep,
            fuel: args.fuel,
            difficulty: args.difficulty,
        }
    }
}

fn main() -> io::Result<()> {
    let args = Args::parse();
    let game_args = GameArgs::from(args);
    
    println!("🚀 SPACE TRAVEL - A Rust Tribute to Ken Thompson's Unix Genesis Game");
    println!("================================================================");
    println!();
    println!("Historical Context:");
    println!("Ken Thompson's 'Space Travel' was written in 1969 for the PDP-7 at Bell Labs.");
    println!("The desire to port this game to cheaper hardware directly motivated");
    println!("Thompson and Ritchie to develop Unix. Unix exists because of a video game!");
    println!();
    println!("This 2025 Rust version honors that legacy with:");
    println!("• Real Newtonian physics simulation");
    println!("• Memory-safe systems programming"); 
    println!("• Concurrent rendering and physics");
    println!("• Terminal graphics (like the original)");
    println!();
    println!("Press Enter to launch...");
    
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    
    run_game(game_args)
}
