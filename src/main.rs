fn is_valid(s: &str) -> bool {
    let mut stack = Vec::with_capacity(s.len());

    for c in s.bytes() {
        match c {
           b'(' | b'{' | b'[' => stack.push(c),
           b')' | b'}' | b']' => {
               let expected = match c {
                   b')' => b'(',
                   b'}' => b'{',
                   b']' => b'[',
                   _ => unreachable!(),
               };
       
               if stack.pop() != Some(expected) {
                   return false;
               }
           }

           _ => return false,
        }
    }

    stack.is_empty()
}

fn main() {
    println!("{}", is_valid("()"));
    println!("{}", is_valid("()[]{}"));
    println!("{}", is_valid("(]"));
    println!("{}", is_valid("([)]"));
    println!("{}", is_valid("{[]}"));
}