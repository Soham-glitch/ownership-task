fn main() {
    let first: &'static str = "Hello, ";
    let second: &'static str = "rust";
    let concatenated_string: String = concatenate_strings(&first, &second);
    println!("{}",concatenated_string);
}
//Create a function called concatenate_strings that takes two string slices as arguments and returns a new String as the result of concatenating the two input strings
fn concatenate_strings(s1: &str, s2: &str) -> String {
    let mut result: String = String::new();
    result.push_str(s1);
    result.push_str(s2);
    result
}