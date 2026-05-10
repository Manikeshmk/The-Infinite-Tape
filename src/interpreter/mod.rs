use std::collections::HashMap;
use std::io::Read;

#[derive(Clone, Debug)]
pub struct BrainfuckInterpreter {
    program: String,
    memory: Vec<u8>,
    data_pointer: usize,
    instruction_pointer: usize,
    output: String,
    loop_map: HashMap<usize, usize>,
    instruction_count: usize,
    max_memory: usize,
    execution_limit: Option<usize>,
    slow_motion: bool,
    debug: bool,
}

impl BrainfuckInterpreter {
    pub fn new(program: &str) -> Self {
        let mut interpreter = BrainfuckInterpreter {
            program: program.to_string(),
            memory: vec![0; 30000],
            data_pointer: 0,
            instruction_pointer: 0,
            output: String::new(),
            loop_map: HashMap::new(),
            instruction_count: 0,
            max_memory: 30000,
            execution_limit: Some(1_000_000_000),
            slow_motion: false,
            debug: false,
        };

        interpreter.precompute_loop_map();
        interpreter
    }

    pub fn enable_slow_motion_mode(&mut self) {
        self.slow_motion = true;
    }

    pub fn enable_debug(&mut self) {
        self.debug = true;
    }

    fn precompute_loop_map(&mut self) {
        let bytes = self.program.as_bytes();
        let mut stack = Vec::new();

        for (i, &byte) in bytes.iter().enumerate() {
            match byte {
                b'[' => stack.push(i),
                b']' => {
                    if let Some(open) = stack.pop() {
                        self.loop_map.insert(open, i);
                        self.loop_map.insert(i, open);
                    }
                }
                _ => {}
            }
        }
    }

    pub fn execute(&mut self) -> Result<(), String> {
        while self.instruction_pointer < self.program.len() {
            self.step()?;

            if let Some(limit) = self.execution_limit {
                if self.instruction_count > limit {
                    return Err("Execution limit exceeded".to_string());
                }
            }
        }

        Ok(())
    }

    pub async fn step(&mut self) -> Result<(), String> {
        if self.instruction_pointer >= self.program.len() {
            return Ok(());
        }

        let instruction = self.program.as_bytes()[self.instruction_pointer] as char;

        match instruction {
            '>' => self.op_move_right(),
            '<' => self.op_move_left(),
            '+' => self.op_increment(),
            '-' => self.op_decrement(),
            '.' => self.op_output(),
            ',' => self.op_input()?,
            '[' => self.op_loop_start(),
            ']' => self.op_loop_end(),
            _ => {} // Ignore comments/unknown characters
        }

        self.instruction_pointer += 1;
        self.instruction_count += 1;

        if self.slow_motion {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }

        Ok(())
    }

    fn op_move_right(&mut self) {
        self.data_pointer += 1;
        if self.data_pointer >= self.max_memory {
            self.memory.resize(self.data_pointer + 1024, 0);
            self.max_memory = self.memory.len();
        }
    }

    fn op_move_left(&mut self) {
        if self.data_pointer > 0 {
            self.data_pointer -= 1;
        }
    }

    fn op_increment(&mut self) {
        self.memory[self.data_pointer] = self.memory[self.data_pointer].wrapping_add(1);
    }

    fn op_decrement(&mut self) {
        self.memory[self.data_pointer] = self.memory[self.data_pointer].wrapping_sub(1);
    }

    fn op_output(&mut self) {
        let value = self.memory[self.data_pointer];
        if value != 0 {
            self.output.push(value as char);
        }
    }

    fn op_input(&mut self) -> Result<(), String> {
        let mut byte = [0u8; 1];
        std::io::stdin()
            .read_exact(&mut byte)
            .map_err(|_| "Failed to read input".to_string())?;
        self.memory[self.data_pointer] = byte[0];
        Ok(())
    }

    fn op_loop_start(&mut self) {
        if self.memory[self.data_pointer] == 0 {
            if let Some(&target) = self.loop_map.get(&self.instruction_pointer) {
                self.instruction_pointer = target;
            }
        }
    }

    fn op_loop_end(&mut self) {
        if self.memory[self.data_pointer] != 0 {
            if let Some(&target) = self.loop_map.get(&self.instruction_pointer) {
                self.instruction_pointer = target;
            }
        }
    }

    pub fn get_output(&self) -> &str {
        &self.output
    }

    pub fn instruction_count(&self) -> usize {
        self.instruction_count
    }

    pub fn memory_usage(&self) -> usize {
        self.memory.iter().filter(|&&x| x != 0).count()
    }

    pub fn current_instruction(&self) -> Option<char> {
        if self.instruction_pointer < self.program.len() {
            Some(self.program.as_bytes()[self.instruction_pointer] as char)
        } else {
            None
        }
    }

    pub fn get_memory_slice(&self, start: usize, len: usize) -> Vec<u8> {
        let end = std::cmp::min(start + len, self.memory.len());
        self.memory[start..end].to_vec()
    }

    pub fn get_data_pointer(&self) -> usize {
        self.data_pointer
    }

    pub fn get_instruction_pointer(&self) -> usize {
        self.instruction_pointer
    }

    pub fn is_finished(&self) -> bool {
        self.instruction_pointer >= self.program.len()
    }

    pub fn get_program(&self) -> &str {
        &self.program
    }
}
