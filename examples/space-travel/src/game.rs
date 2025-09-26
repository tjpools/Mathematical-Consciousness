//! Game state and simulation module

use crate::physics::{Vec2, CelestialBody, Spacecraft};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEvent},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::{
    io::{self, stdout, Write},
    time::{Duration, Instant},
};


/// Game arguments and configuration
#[derive(Debug, Clone)]
pub struct GameArgs {
    pub debug: bool,
    pub timestep: f64,
    pub fuel: f64,
    pub difficulty: String,
}

impl Default for GameArgs {
    fn default() -> Self {
        Self {
            debug: false,
            timestep: 0.01,
            fuel: 1000.0,
            difficulty: "normal".to_string(),
        }
    }
}

/// Game state and simulation
pub struct SpaceTravel {
    pub spacecraft: Spacecraft,
    pub celestial_bodies: Vec<CelestialBody>,
    pub game_time: f64,
    pub dt: f64,
    pub score: u64,
    pub width: u16,
    pub height: u16,
    pub camera_offset: Vec2,
    pub zoom: f64,
    pub debug_mode: bool,
}

impl SpaceTravel {
    pub fn new(args: &GameArgs) -> io::Result<Self> {
        let (width, height) = terminal::size()?;
        
        // Create the solar system (simplified)
        let mut bodies = Vec::new();
        
        // Sun at center
        bodies.push(CelestialBody::new(
            "Sun",
            Vec2::new(0.0, 0.0),
            Vec2::zero(),
            1000.0, // Massive
            5.0,
            "yellow",
            '*',
        ));
        
        // Earth
        bodies.push(CelestialBody::new(
            "Earth",
            Vec2::new(100.0, 0.0),
            Vec2::new(0.0, 10.0),
            10.0,
            2.0,
            "blue",
            'E',
        ));
        
        // Mars
        bodies.push(CelestialBody::new(
            "Mars",
            Vec2::new(150.0, 0.0),
            Vec2::new(0.0, 8.0),
            5.0,
            1.5,
            "red",
            'M',
        ));
        
        // Start spacecraft near Earth
        let spacecraft = Spacecraft::new(Vec2::new(105.0, 0.0), args.fuel);
        
        Ok(Self {
            spacecraft,
            celestial_bodies: bodies,
            game_time: 0.0,
            dt: args.timestep,
            score: 0,
            width,
            height,
            camera_offset: Vec2::zero(),
            zoom: 1.0,
            debug_mode: args.debug,
        })
    }
    
    /// Update physics simulation
    pub fn update(&mut self) {
        // Update celestial body positions (they also move!)
        for body in &mut self.celestial_bodies {
            body.position = body.position + body.velocity * self.dt;
        }
        
        // Apply gravity to spacecraft
        self.spacecraft.apply_gravity(&self.celestial_bodies, self.dt);
        
        // Update spacecraft position
        self.spacecraft.update_position(self.dt);
        
        // Update camera to follow spacecraft
        self.camera_offset = self.spacecraft.position;
        
        self.game_time += self.dt;
        self.score += 1;
    }
    
    /// Handle player input
    pub fn handle_input(&mut self, key: KeyCode) {
        let thrust_direction = match key {
            KeyCode::Up | KeyCode::Char('w') => Some(Vec2::new(0.0, -1.0)),
            KeyCode::Down | KeyCode::Char('s') => Some(Vec2::new(0.0, 1.0)),
            KeyCode::Left | KeyCode::Char('a') => Some(Vec2::new(-1.0, 0.0)),
            KeyCode::Right | KeyCode::Char('d') => Some(Vec2::new(1.0, 0.0)),
            KeyCode::Char('+') => {
                self.zoom *= 1.1;
                None
            }
            KeyCode::Char('-') => {
                self.zoom /= 1.1;
                None
            }
            _ => None,
        };
        
        if let Some(direction) = thrust_direction {
            self.spacecraft.apply_thrust(direction, self.dt);
        }
    }
    
    /// Convert world coordinates to screen coordinates
    pub fn world_to_screen(&self, world_pos: Vec2) -> (u16, u16) {
        let relative = world_pos - self.camera_offset;
        let screen_x = (self.width as f64 / 2.0 + relative.x * self.zoom) as u16;
        let screen_y = (self.height as f64 / 2.0 + relative.y * self.zoom) as u16;
        (screen_x.min(self.width - 1), screen_y.min(self.height - 1))
    }
    
    /// Render the game
    pub fn render(&self) -> io::Result<()> {
        let mut stdout = stdout();
        
        // Clear screen
        queue!(stdout, Clear(ClearType::All))?;
        
        // Draw celestial bodies
        for body in &self.celestial_bodies {
            let (x, y) = self.world_to_screen(body.position);
            if x < self.width && y < self.height {
                let color = match body.color.as_str() {
                    "yellow" => Color::Yellow,
                    "blue" => Color::Blue,
                    "red" => Color::Red,
                    _ => Color::White,
                };
                
                queue!(
                    stdout,
                    MoveTo(x, y),
                    SetForegroundColor(color),
                    Print(body.symbol),
                    ResetColor
                )?;
            }
        }
        
        // Draw spacecraft trail
        for trail_pos in &self.spacecraft.trail {
            let (x, y) = self.world_to_screen(*trail_pos);
            if x < self.width && y < self.height {
                queue!(
                    stdout,
                    MoveTo(x, y),
                    SetForegroundColor(Color::DarkGrey),
                    Print('.'),
                    ResetColor
                )?;
            }
        }
        
        // Draw spacecraft
        let (ship_x, ship_y) = self.world_to_screen(self.spacecraft.position);
        if ship_x < self.width && ship_y < self.height {
            queue!(
                stdout,
                MoveTo(ship_x, ship_y),
                SetForegroundColor(Color::Green),
                Print('▲'),
                ResetColor
            )?;
        }
        
        // Draw UI
        self.draw_ui(&mut stdout)?;
        
        stdout.flush()
    }
    
    /// Draw user interface
    pub fn draw_ui(&self, stdout: &mut io::Stdout) -> io::Result<()> {
        // Status line
        queue!(
            stdout,
            MoveTo(0, 0),
            SetForegroundColor(Color::White),
            Print(format!(
                "SPACE TRAVEL | Fuel: {:.1} | Speed: {:.1} | Score: {} | Time: {:.1}s",
                self.spacecraft.fuel,
                self.spacecraft.velocity.magnitude(),
                self.score,
                self.game_time
            )),
            ResetColor
        )?;
        
        // Controls
        queue!(
            stdout,
            MoveTo(0, 1),
            SetForegroundColor(Color::DarkGrey),
            Print("Controls: WASD/Arrows=Thrust, +/-=Zoom, Q=Quit"),
            ResetColor
        )?;
        
        // Debug info
        if self.debug_mode {
            queue!(
                stdout,
                MoveTo(0, self.height - 3),
                SetForegroundColor(Color::Yellow),
                Print(format!(
                    "DEBUG | Pos: ({:.1}, {:.1}) | Vel: ({:.1}, {:.1}) | Zoom: {:.2}",
                    self.spacecraft.position.x,
                    self.spacecraft.position.y,
                    self.spacecraft.velocity.x,
                    self.spacecraft.velocity.y,
                    self.zoom
                )),
                ResetColor
            )?;
        }
        
        // Ken Thompson tribute
        queue!(
            stdout,
            MoveTo(0, self.height - 1),
            SetForegroundColor(Color::Magenta),
            Print("\"Space Travel\" - Honoring Ken Thompson's game that inspired Unix (1969)"),
            ResetColor
        )?;
        
        Ok(())
    }
}

/// Main game loop
pub fn run_game(args: GameArgs) -> io::Result<()> {
    // Setup terminal
    terminal::enable_raw_mode()?;
    execute!(stdout(), EnterAlternateScreen, Hide)?;
    
    let mut game = SpaceTravel::new(&args)?;
    let mut last_update = Instant::now();
    
    // Game loop
    loop {
        // Handle input (non-blocking)
        if event::poll(Duration::from_millis(16))? {
            if let Event::Key(KeyEvent { code, .. }) = event::read()? {
                match code {
                    KeyCode::Char('q') | KeyCode::Esc => break,
                    _ => game.handle_input(code),
                }
            }
        }
        
        // Update physics at consistent rate
        let now = Instant::now();
        if now.duration_since(last_update) >= Duration::from_millis(16) {
            game.update();
            game.render()?;
            last_update = now;
        }
        
        // Small delay to prevent excessive CPU usage
        std::thread::sleep(Duration::from_millis(1));
    }
    
    // Cleanup
    execute!(stdout(), Show, LeaveAlternateScreen)?;
    terminal::disable_raw_mode()?;
    
    println!("\nThanks for playing Space Travel!");
    println!("Final Score: {}", game.score);
    println!("Time Survived: {:.1} seconds", game.game_time);
    println!("\nIn memory of Ken Thompson's original Space Travel (1969)");
    println!("- The game that inspired the creation of Unix itself!");
    
    Ok(())
}
