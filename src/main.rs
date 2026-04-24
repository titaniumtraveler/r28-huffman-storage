fn main() {
    let leafs = [
        'e', 'n', 'o', 'u', 'a', 't', 'm', //
        'i', 'x', 'p', 'h', 's', 'r', 'l', 'f', ' ',
    ];
    let instructions = [
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::NewNode,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::Leaf,
        Instruction::Leaf,
    ];

    println!("leaf count: {}", leafs.iter().count());
    println!("instruction count: {}", instructions.iter().count());
    println!(
        "leaf instruction count: {}",
        instructions
            .iter()
            .filter(|instruction| matches!(instruction, Instruction::Leaf))
            .count()
    );
    println!(
        "node instruction count: {}",
        instructions
            .iter()
            .filter(|instruction| matches!(instruction, Instruction::NewNode))
            .count()
    );
    println!();
    println!("Encodings:");
    for (leaf, encoding) in Decode::new(leafs.into_iter(), instructions.into_iter()) {
        print!("{leaf:?}: ");
        for bit in encoding {
            match bit {
                false => print!("0"),
                true => print!("1"),
            }
        }
        println!();
    }
}

enum Node {
    Left = 0,
    Right = 1,
}

#[derive(Debug, Clone, Copy)]
enum Instruction {
    NewNode = 0,
    Leaf = 1,
}

struct Decode<I, L> {
    stack: Vec<Node>,
    instructions: I,
    leafs: L,
}
impl<I, L> Decode<I, L> {
    fn new(leafs: L, instructions: I) -> Self {
        Self {
            stack: Vec::new(),
            instructions,
            leafs,
        }
    }
}

impl<I: Iterator<Item = Instruction>, L: Iterator> Iterator for Decode<I, L> {
    type Item = (L::Item, Vec<bool>);
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            match self.instructions.next()? {
                Instruction::NewNode => {
                    self.stack.push(Node::Left);
                }
                Instruction::Leaf => {
                    let res = (
                        self.leafs
                            .next()
                            .expect("there need to be as many leafs as `Instruction::Leaf`s"),
                        self.stack
                            .iter()
                            .skip(1)
                            .map(|node| !matches!(node, Node::Left))
                            .collect(),
                    );

                    loop {
                        match self.stack.pop().expect("stack must never be empty") {
                            Node::Left => {
                                self.stack.push(Node::Right);
                                break;
                            }
                            Node::Right => {}
                        }
                    }

                    break Some(res);
                }
            }
        }
    }
}
