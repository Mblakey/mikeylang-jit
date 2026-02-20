
use interpreter::parser::{ASTNodeKind,LexerState};

use std::collections::HashMap;

pub struct Interpreter {
    state: LexerState,
    stack: Vec<ASTNodeKind>,
    buffer: String,
    var_map: HashMap<String,ASTNodeKind>
}

impl Interpreter {
    pub fn new() -> Interpreter {
        Interpreter {
            state: LexerState::Unknown,
            stack: Vec::new(),
            buffer: String::new(),
            var_map: HashMap::new()
        }
    }
    
    /* temporory bool placement before we decide errors */
    pub fn interpret(&mut self, buffer: &str) -> bool {
        let mut i: usize = 0; 
        let len: usize = buffer.len(); 
        let chars: Vec<char> = buffer.chars().collect();

        while (i < len) {
            match (self.state) {
                LexerState::Unknown => {
                    while (i < len) {
                        let ch: char = chars[i]; 
                        match ch { 
                            ' ' | '\t' | '\n' => {
                                i += 1;
                                continue;
                            }

                            'a'..='z' | 'A'..='Z' => {
                                self.state = LexerState::Variable;
                                break;
                            }

                            '0'..='9' => {
                                self.state = LexerState::Number; 
                                break;
                            }

                            '\'' | '\"' => {
                                self.state = LexerState::String; 
                                break;
                            }

                            '+' => {
                                i += 1;
                                break;
                            }
                            
                            '-' => {
                                i += 1;
                                break;
                            }
                            
                            '=' => {
                                i += 1;
                                break;
                            }

                            '*' => {
                                i += 1;
                                break;
                            }

                            '/' => {
                                i += 1;
                                break;
                            }

                            '(' => {
                                i += 1;
                            }

                            ')' => {
                                i += 1;
                            }

                            ';' => {
                                i += 1;
                                break;
                            }

                            _ => { panic!("Error: unhandled character {}\n", ch); }
                        }
                    }
                }

                LexerState::Variable => {
                    while (i < len) {
                        let ch: char = chars[i]; 
                        match ch {
                            ';' => {
                                if (!self.buffer.is_empty()) {
                                    let buf_clone: String = self.buffer.clone();
                                    // ..
                                    self.buffer.clear();
                                }

                                self.state = LexerState::Unknown; 
                                i += 1;
                                break;
                            }
                            /* terminate expression, will map to a simple print out */
                            ' ' | '\t' | '\n' =>  {
                                if (!self.buffer.is_empty()) {
                                    let buf_clone: String = self.buffer.clone();
                                    // ..
                                    self.buffer.clear();
                                }

                                self.state = LexerState::Unknown; 
                                i += 1;
                                break;
                            } 
                            
                            /* end state, create an operator, reset */
                            '+' | '-' | '=' | '*' | '/' => {
                                if (!self.buffer.is_empty()) {
                                    let buf_clone: String = self.buffer.clone();
                                    // ..
                                    self.buffer.clear();
                                }

                                /* no advance, keep creation logic at one point */
                                self.state = LexerState::Unknown; 
                                break;
                            }
                             _ =>  { self.buffer.push(ch); i += 1; } 
                        }
                    }
                }

                LexerState::Number => {
                    while (i < len) {
                        let ch: char = chars[i]; 
                        match ch {
                            ';' => {
                                if (!self.buffer.is_empty()) {
                                    self.buffer.clear();
                                }

                                i += 1;
                                self.state = LexerState::Unknown; 
                                break;
                            }

                            ' ' | '\t' | '\n' =>  {
                                if (!self.buffer.is_empty()) {
                                    self.buffer.clear();
                                }
                                i += 1;
                                self.state = LexerState::Unknown; 
                                break;
                            } 
                            
                            /* end state, create an operator, reset */
                            '+' | '-' | '=' | '*' | '/' | '(' | ')' => {
                                if (!self.buffer.is_empty()) {
                                    self.buffer.clear();
                                }

                                /* no advance, keep creation logic at one point */
                                self.state = LexerState::Unknown; 
                                break;
                            }
                            
                            '.' => { self.buffer.push(ch); i += 1; } /* node that gets added is float */
                            '0'..='9' => { self.buffer.push(ch); i += 1; }

                            _ => {
                                panic!("Error: invalid syntax for numerical definition\n");
                            }
                        }
                    }
                }

                _ => { panic!("Error: unhandled lexer state\n") }
            }
        }


        return true; 
    }
}
