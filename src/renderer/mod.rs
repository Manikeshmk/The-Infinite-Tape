use crossterm::{
    cursor::{Hide, Show, MoveTo},
    execute,
    style::{Color, SetForegroundColor, ResetColor},
    terminal::{size, Clear, ClearType},
};
use std::io::{self, Write};
use crate::interpreter::BrainfuckInterpreter;
use crate::universe::Universe;

pub struct Renderer {
    width: u16,
    height: u16,
    frame_count: u32,
}

impl Renderer {
    pub fn new() -> Self {
        let (w, h) = size().unwrap_or((80, 24));
        Renderer {
            width: w,
            height: h,
            frame_count: 0,
        }
    }

    pub fn render(&mut self, universe: &Universe) -> Result<(), Box<dyn std::error::Error>> {
        let mut stdout = io::stdout();
        let (w, h) = size()?;

        if w != self.width || h != self.height {
            self.width = w;
            self.height = h;
        }

        execute!(
            stdout,
            Clear(ClearType::All),
            MoveTo(0, 0),
            Hide
        )?;

        self.render_universe(&mut stdout, universe)?;
        self.render_ui(&mut stdout, universe)?;

        execute!(stdout, Show)?;
        stdout.flush()?;

        self.frame_count += 1;
        Ok(())
    }

    fn render_universe(&self, stdout: &mut io::Stdout, universe: &Universe) -> Result<(), Box<dyn std::error::Error>> {
        let viewport = universe.get_viewport();
        let width = self.width as usize;
        let height = (self.height - 3) as usize;

        execute!(
            stdout,
            SetForegroundColor(Color::Green)
        )?;

        for (row, &chunk) in viewport.iter().enumerate().take(height) {
            if row == 0 {
                execute!(stdout, MoveTo(0, row as u16))?;
            }

            let ascii_line = self.chunk_to_ascii(chunk);
            let display_line = if ascii_line.len() > width {
                ascii_line[..width].to_string()
            } else {
                format!("{:<width$}", ascii_line, width = width)
            };

            write!(stdout, "{}", display_line)?;
            if row < height - 1 {
                write!(stdout, "\r\n")?;
            }
        }

        execute!(stdout, ResetColor)?;
        Ok(())
    }

    fn chunk_to_ascii(&self, chunk: u64) -> String {
        let symbols = vec!['.', '•', '*', '+', '@', '#', '^', '~', ' '];
        let mut result = String::new();

        for i in 0..8 {
            let byte = ((chunk >> (i * 8)) & 0xFF) as u8;
            let idx = (byte as usize) % symbols.len();
            result.push(symbols[idx]);
        }

        result
    }

    fn render_ui(&self, stdout: &mut io::Stdout, universe: &Universe) -> Result<(), Box<dyn std::error::Error>> {
        let status_line = self.height - 2;

        execute!(
            stdout,
            MoveTo(0, status_line),
            SetForegroundColor(Color::Cyan)
        )?;

        let status = format!(
            "▶ Seed: {} | Pos: ({},{}) | FPS: {} | Zoom: {}x",
            universe.seed(),
            universe.camera_x(),
            universe.camera_y(),
            60,
            universe.zoom()
        );

        let padded = if status.len() < self.width as usize {
            format!("{:<width$}", status, width = self.width as usize)
        } else {
            status[..self.width as usize].to_string()
        };

        write!(stdout, "{}", padded)?;

        let help_line = self.height - 1;
        execute!(
            stdout,
            MoveTo(0, help_line),
            SetForegroundColor(Color::DarkGrey)
        )?;

        let help = "W/A/S/D:Move Q/E:Zoom Space:Pause D:Debug R:Reset ESC:Quit";
        let help_padded = if help.len() < self.width as usize {
            format!("{:<width$}", help, width = self.width as usize)
        } else {
            help[..self.width as usize].to_string()
        };

        write!(stdout, "{}", help_padded)?;
        execute!(stdout, ResetColor)?;

        Ok(())
    }

    pub fn render_debug_state(&mut self, interpreter: &BrainfuckInterpreter) -> Result<(), Box<dyn std::error::Error>> {
        let mut stdout = io::stdout();

        execute!(
            stdout,
            Clear(ClearType::All),
            MoveTo(0, 0)
        )?;

        // Header
        execute!(
            stdout,
            SetForegroundColor(Color::Cyan)
        )?;
        writeln!(stdout, "╔════════════════════════════════════════════════════════════╗")?;
        writeln!(stdout, "║          Brainfuck Slow-Motion Debug Visualizer            ║")?;
        writeln!(stdout, "╚════════════════════════════════════════════════════════════╝")?;
        execute!(stdout, ResetColor)?;

        // Program display
        execute!(
            stdout,
            SetForegroundColor(Color::Yellow)
        )?;
        writeln!(stdout, "\n📝 Program:")?;
        execute!(stdout, ResetColor)?;

        let program = interpreter.get_program();
        let ip = interpreter.get_instruction_pointer();
        let line_width = 60;

        for (chunk_idx, chunk) in program.as_bytes().chunks(line_width).enumerate() {
            let start_pos = chunk_idx * line_width;
            print!("   ");
            for (offset, &byte) in chunk.iter().enumerate() {
                let pos = start_pos + offset;
                if pos == ip {
                    execute!(stdout, SetForegroundColor(Color::Red))?;
                    write!(stdout, "[{}]", byte as char)?;
                    execute!(stdout, ResetColor)?;
                } else if matches!(byte, b'>' | b'<' | b'+' | b'-' | b'.' | b',' | b'[' | b']') {
                    execute!(stdout, SetForegroundColor(Color::Green))?;
                    write!(stdout, "{}", byte as char)?;
                    execute!(stdout, ResetColor)?;
                } else {
                    write!(stdout, "{}", byte as char)?;
                }
            }
            writeln!(stdout)?;
        }

        // Memory tape visualization
        execute!(
            stdout,
            SetForegroundColor(Color::Magenta)
        )?;
        writeln!(stdout, "\n🧠 Memory Tape (around pointer):")?;
        execute!(stdout, ResetColor)?;

        let dp = interpreter.get_data_pointer();
        let start = if dp > 5 { dp - 5 } else { 0 };
        let end = std::cmp::min(start + 12, 30000);
        let memory = interpreter.get_memory_slice(start, end - start);

        print!("   ");
        for i in start..end {
            if i == dp {
                execute!(stdout, SetForegroundColor(Color::Red))?;
                write!(stdout, "[{:3}]", memory.get(i - start).unwrap_or(&0))?;
                execute!(stdout, ResetColor)?;
            } else {
                execute!(stdout, SetForegroundColor(Color::Cyan))?;
                write!(stdout, "[{:3}]", memory.get(i - start).unwrap_or(&0))?;
                execute!(stdout, ResetColor)?;
            }
        }
        writeln!(stdout)?;

        print!("    ");
        for i in start..end {
            if i == dp {
                execute!(stdout, SetForegroundColor(Color::Red))?;
                write!(stdout, "  ↑  ")?;
                execute!(stdout, ResetColor)?;
            } else {
                write!(stdout, "     ")?;
            }
        }
        writeln!(stdout)?;

        // Statistics
        execute!(
            stdout,
            SetForegroundColor(Color::Green)
        )?;
        writeln!(stdout, "\n📊 Execution Stats:")?;
        execute!(stdout, ResetColor)?;

        writeln!(stdout, "   Instructions executed: {}", interpreter.instruction_count())?;
        writeln!(stdout, "   Data pointer: {}", interpreter.get_data_pointer())?;
        writeln!(stdout, "   Instruction pointer: {}/{}",
            interpreter.get_instruction_pointer(),
            program.len())?;
        writeln!(stdout, "   Memory cells used: {}", interpreter.memory_usage())?;

        // Output
        execute!(
            stdout,
            SetForegroundColor(Color::Green)
        )?;
        writeln!(stdout, "\n📤 Output:")?;
        execute!(stdout, ResetColor)?;
        let output = interpreter.get_output();
        if output.is_empty() {
            writeln!(stdout, "   (no output yet)")?;
        } else {
            let preview = if output.len() > 100 {
                format!("{}...", &output[..100])
            } else {
                output.to_string()
            };
            writeln!(stdout, "   {}", preview)?;
        }

        execute!(
            stdout,
            SetForegroundColor(Color::DarkGrey)
        )?;
        writeln!(stdout, "\n(Press any key to step, or ESC to exit)")?;
        execute!(stdout, ResetColor)?;

        stdout.flush()?;
        Ok(())
    }
}
