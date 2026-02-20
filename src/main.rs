
mod parser;
use parser::{Parser, ASTNode, ASTNodeKind};

fn print_ast(ast: &[ASTNode], root_id: usize) {
    fn print_node(
        ast: &[ASTNode],
        node_id: usize,
        prefix: String,
        is_last: bool,
    ) 
    {
        let node = &ast[node_id];
        let kind: &ASTNodeKind = node.get_kind(); 

        // branch drawing
        let branch = if is_last { "└── " } else { "├── " };
        println!("{}{}{}", prefix, branch, kind);

        // prepare next prefix
        let new_prefix = if is_last {
            format!("{}    ", prefix)
        } else {
            format!("{}│   ", prefix)
        };

        // recurse only for Expr
        if let ASTNodeKind::Expr(children) = kind {
            for (i, &child_id) in children.iter().enumerate() {
                let last = i == children.len() - 1;
                print_node(ast, child_id, new_prefix.clone(), last);
            }
        }
    }

    // root prints without branch
    println!("{}", ast[root_id].get_kind());

    if let ASTNodeKind::Expr(children) = &ast[root_id].get_kind() {
        for (i, &child_id) in children.iter().enumerate() {
            let last = i == children.len() - 1;
            print_node(ast, child_id, String::new(), last);
        }
    }
}


fn main() {
    let mut parser: Parser = Parser::new(); 
    parser.ast_init(); /* compilation mode */

    let input: &str  = concat!(
            "x = 32;\n",
            "y = 24 + (2*2);\n",
            "z = x + y;\n",
            "z;\n"
        ); 

    let ast: Vec<ASTNode> = parser.parse(input).unwrap();
    print_ast(ast.as_slice(), 0);

    std::process::exit(0);
}
