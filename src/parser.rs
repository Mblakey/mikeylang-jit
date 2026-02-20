#![allow(unused_parens)]

use std::fmt;

pub enum OpCode {
    ADD,
    SUB,
    MULT,
    DIV,
    EQ,
}

impl fmt::Display for OpCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            OpCode::ADD => { write!(f, "+")}
            OpCode::SUB => { write!(f, "-")}
            OpCode::MULT => { write!(f, "*")}
            OpCode::DIV => { write!(f, "/")}
            OpCode::EQ => { write!(f, "=")}
        }
    }
}


pub enum ASTNodeKind {
   Integer(i64),
   Float(f64),
   String(String),
   Operator(OpCode),
   Var(String),
   Expr(Vec<usize>),
}


impl fmt::Display for ASTNodeKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ASTNodeKind::Expr { .. } => {
                write!(f, "Expr")
            }

            ASTNodeKind::Var(name_) => {
                write!(f, "Var({})", name_)
            }

            ASTNodeKind::Integer(n_) => {
                write!(f, "Integer({})", n_)
            }


            ASTNodeKind::Float(f_) => {
                write!(f, "Float({})", f_)
            }

            ASTNodeKind::String(s_) => {
                write!(f, "String({})", s_)
            }

            ASTNodeKind::Operator(c_) => {
                write!(f, "Op({})", c_)
            }
        }
    }
}


pub struct ASTNode {
    parent: usize,
    kind: ASTNodeKind, 
}


impl ASTNode {
    pub fn get_parent(&self) -> usize {
        return self.parent; 
    }


    pub fn get_kind(&self) -> &ASTNodeKind {
        return &self.kind; 
    }


    fn set_parent(&mut self, p: usize) {
        self.parent = p; 
    }

    fn expr() -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::Expr(Vec::new()),
        }
    }


    fn integer(i: i64) -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::Integer(i),
        }
    }


    fn float(f: f64) -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::Float(f),
        }
    }


    fn string(str: String) -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::String(str),
        }
    }

    fn var(str: String) -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::Var(str),
        }
    }

    fn operator(opcode: OpCode) -> ASTNode {
        return ASTNode {
            parent: 0,
            kind: ASTNodeKind::Operator(opcode),
        }
    }


    fn add_child(&mut self, child_idx: usize) {
        match &mut self.kind {
            ASTNodeKind::Expr(children) => children.push(child_idx),
            _ => panic!("add_child called on non-Expr node"),
        }
    }
}


#[derive(Debug)]
enum ParserErrorKind {
    UnexpectedToken,
}

#[derive(Debug)]
pub struct ParserError {
    line: usize, 
    col: usize,
    kind: ParserErrorKind,
}

impl ParserError {
    fn message(&self) -> &'static str {
        match self.kind {
            ParserErrorKind::UnexpectedToken => "Unexpected Token",
        }
    }
}


pub enum LexerState {
    Variable,   
    Number,
    String,
    Unknown,
}


pub struct Parser {
    ast: Vec<ASTNode>, 
    buffer: String,
    expr_stack: Vec<usize>,
    state: LexerState,
    expr_id: usize,
    root_id: usize,
}



impl Parser {
    pub fn new() -> Parser {
        return Parser { 
            ast: Vec::new(), 
            buffer: String::new(),
            expr_stack: Vec::new(),
            state: LexerState::Unknown,
            expr_id: 0,
            root_id: 0,
        }
    }

    fn create_node_integer(&mut self, i: i64) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::integer(i));
       return idx;
    }


    fn create_node_float(&mut self, f: f64) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::float(f));
       return idx;
    }


    fn create_node_string(&mut self, s: String) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::string(s));
       return idx;
    }


    fn create_node_expr(&mut self) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::expr());
       return idx;
    }


    fn create_node_var(&mut self, v: String) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::var(v));
       return idx;
    }

    fn create_node_operator(&mut self, o: OpCode) -> usize {
       let idx: usize =  self.ast.len(); 
       self.ast.push(ASTNode::operator(o));
       return idx;
    }

    fn add_to_expr(&mut self, expr_id: usize, child_id: usize) {
        let expr: &mut ASTNode = &mut self.ast[expr_id]; 
        expr.add_child(child_id);

        let child: &mut ASTNode = &mut self.ast[child_id]; 
        child.set_parent(expr_id);
    }

    pub fn ast_init(&mut self) {
        self.ast.reserve(64);
        self.root_id = self.create_node_expr(); 
        self.expr_id = self.create_node_expr();
    }
    
    /* invalidates the parser after the AST return */
    pub fn parse(mut self, buffer: &str) -> Result<Vec<ASTNode>, ParserError> {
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
                                let op_id = self.create_node_operator(OpCode::ADD);
                                self.add_to_expr(self.expr_id, op_id);
                                i += 1;
                                break;
                            }
                            
                            '-' => {
                                let op_id = self.create_node_operator(OpCode::SUB);
                                self.add_to_expr(self.expr_id, op_id);
                                i += 1;
                                break;
                            }
                            
                            '=' => {
                                let op_id = self.create_node_operator(OpCode::EQ);
                                self.add_to_expr(self.expr_id, op_id);
                                i += 1;
                                break;
                            }

                            '*' => {
                                let op_id = self.create_node_operator(OpCode::MULT);
                                self.add_to_expr(self.expr_id, op_id);
                                i += 1;
                                break;
                            }

                            '/' => {
                                let op_id = self.create_node_operator(OpCode::DIV);
                                self.add_to_expr(self.expr_id, op_id);
                                i += 1;
                                break;
                            }

                            '(' => {
                                self.expr_stack.push(self.expr_id);
                                self.expr_id = self.create_node_expr(); 
                                i += 1;
                            }

                            ')' => {
                                if (self.expr_stack.is_empty()) {
                                    panic!("Error: unmatched bracket\n");
                                }

                                let prev_id = *self.expr_stack.last().unwrap(); 
                                self.add_to_expr(prev_id, self.expr_id);
                                self.expr_id = prev_id; 

                                self.expr_stack.pop(); 
                                i += 1;
                            }

                            ';' => {
                                if (!self.expr_stack.is_empty()) {
                                    panic!("unresolved nested expressions");
                                }

                                self.add_to_expr(self.root_id, self.expr_id);
                                self.expr_id = self.create_node_expr(); 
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
                                    let buf_clone = self.buffer.clone();
                                    let var_id = self.create_node_var(buf_clone);
                                    self.add_to_expr(self.expr_id, var_id);
                                    self.buffer.clear();
                                }

                                if (!self.expr_stack.is_empty()) {
                                    panic!("unresolved nested expressions");
                                }

                                self.add_to_expr(self.root_id, self.expr_id);
                                self.expr_id = self.create_node_expr(); 

                                self.state = LexerState::Unknown; 
                                i += 1;
                                break;
                            }
                            /* terminate expression, will map to a simple print out */
                            ' ' | '\t' | '\n' =>  {
                                if (!self.buffer.is_empty()) {
                                    let buf_clone: String = self.buffer.clone(); 
                                    let var_id = self.create_node_var(buf_clone);
                                    self.add_to_expr(self.expr_id, var_id);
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
                                    let var_id = self.create_node_var(buf_clone);
                                    self.add_to_expr(self.expr_id, var_id);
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
                                    let num_id = self.create_node_integer(self.buffer.parse().unwrap());
                                    self.add_to_expr(self.expr_id, num_id);
                                    self.buffer.clear();
                                }

                                if (!self.expr_stack.is_empty()) {
                                    panic!("unresolved nested expressions");
                                }

                                self.add_to_expr(self.root_id, self.expr_id);
                                self.expr_id = self.create_node_expr(); 

                                i += 1;
                                self.state = LexerState::Unknown; 
                                break;
                            }

                            ' ' | '\t' | '\n' =>  {
                                if (!self.buffer.is_empty()) {
                                    let num_id = self.create_node_integer(self.buffer.parse().unwrap());
                                    self.add_to_expr(self.expr_id, num_id);
                                    self.buffer.clear();
                                }
                                i += 1;
                                self.state = LexerState::Unknown; 
                                break;
                            } 
                            
                            /* end state, create an operator, reset */
                            '+' | '-' | '=' | '*' | '/' | '(' | ')' => {
                                if (!self.buffer.is_empty()) {
                                    let num_id = self.create_node_integer(self.buffer.parse().unwrap());
                                    self.add_to_expr(self.expr_id, num_id);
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

        return Ok(self.ast);
    }
}


#[cfg(test)]
mod tests {
    use super::*;    // import everything from parent module

    #[test]
    fn test_single_integer() {
        let mut parser = Parser::new();
        parser.ast_init();
        let ast = parser.parse("42").unwrap();

        assert_eq!(ast.len(), 2);
        assert!(matches!(ast[0].kind, ASTNodeKind::Expr(_)));
        if let ASTNodeKind::Integer(n) = ast[1].kind {
            assert_eq!(n, 42);
        } else {
            panic!("expected Integer node");
        }
    }
}
