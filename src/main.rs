use std::collections::HashMap;
use std::fs::File;
use std::io::Read;

// remove last character of &str
// source: https://users.rust-lang.org/t/how-to-remove-last-character-from-str/68607/2
trait RemoveLast {
    fn remove_last(&self) -> &Self;
}
impl RemoveLast for str {
    fn remove_last(&self) -> &Self {
        self.strip_suffix(|_: char| true).unwrap_or(self)
    }
}

struct Interperter {
    registers: HashMap<String, i32>,
    contents: String,
    // lines: Vec<String>,
    curr_line: usize,
    had_err: bool,
    err_msg: String,
    tags: HashMap<String, usize>,
}

impl Interperter {
    fn new() -> Interperter {
        let mut reg = HashMap::new();
        reg.insert("x0".to_string(), 0);
        reg.insert("x1".to_string(), 0);
        reg.insert("x2".to_string(), 0);
        reg.insert("x3".to_string(), 0);
        reg.insert("x4".to_string(), 0);
        reg.insert("x5".to_string(), 0);
        return Interperter {
            registers: reg,
            contents: String::new(),
            // lines: Vec::new(),
            curr_line: 0,
            had_err: false,
            err_msg: "".to_string(),
            tags: HashMap::new(),
        };
    }

    fn set_err(&mut self, msg: String) {
        self.had_err = true;
        self.err_msg = msg;
    }

    fn report_err(&self) {
        println!("ERROR in line {}: {}", self.curr_line, self.err_msg);
    }

    fn show_register(&self, key: &str) {
        let value = self.registers.get(key).copied().unwrap_or(0);
        println!("{key}:{value}");
    }

    fn read_register(&self, key: String) -> i32 {
        let value = self.registers.get(&key).copied().unwrap_or(0);
        value
    }

    fn write_register(&mut self, key: String, value: i32) -> bool {
        if self.registers.contains_key(&key) {
            self.registers.insert(key, value);
            return true;
        }
        false
    }

    // begin instruction functions
    fn rvi_add(&mut self, rd: String, rs1: String, rs2: String) {
        let a = self.read_register(rs1.clone()).clone();
        let b = self.read_register(rs2.clone()).clone();
        let c = a + b;
        if self.write_register(rd.clone(), c) {
            println!("rvi_add {rd} {rs1} {rs2}");
        }
    }

    fn rvi_addi(&mut self, rd: String, rs1: String, imm: String) {
        let is_num = imm.trim().parse::<i32>();
        match is_num {
            Ok(_ok) => {
                let a = self.read_register(rs1.clone()).clone();
                let b = a + is_num.clone().unwrap();
                if self.write_register(rd.clone(), b) {
                    println!("rvi_addi {rd} {rs1} {imm}");
                }
            }
            Err(_e) => println!("not numeric"),
        }
    }

    fn rvi_beq(&mut self, rs1: String, rs2: String) -> bool {
        let a = self.read_register(rs1.clone()).clone();
        let b = self.read_register(rs2.clone()).clone();
        return a == b;
    }
    // end instructions functions

    fn load_file(&mut self, filename: String) {
        let mut file = match File::open(filename) {
            Ok(file) => file,
            Err(err) => panic!("could not open file: {}", err),
        };

        match file.read_to_string(&mut self.contents) {
            Ok(_) => {}
            Err(err) => panic!("could not read file: {}", err),
        }
    }

    fn detect_tag(&mut self, tokens: Vec<&str>) -> bool {
        // TODO: if there are more than one throw error?
        if tokens[0].ends_with(':') {
            let name = tokens[0].remove_last();
            println!("TAG: {name}");
            self.tags.insert(name.to_string(), self.curr_line);
            return true;
        } else {
            false
        }
    }

    fn get_tag_line(&mut self, tag: String) -> usize {
        // TODO:
        // find the tag in the tags map
        // have a 'searched till line' var
        // if tag is not there
        // search for that
        // cloud add any that is not current to the map
        // also update 'searched till line'

        let line = self.tags.get(&tag.to_string());
        if line == None {
            0;
            // let binding = self.contents.clone();
            // let lines: Vec<_> = binding.lines().collect::<Vec<_>>();
            // for i in 0..lines.len() {
            //     let current = lines[i];
            //     if self.eval_line(current, i) {
            //         self.report_err();
            //         break;
            //     }
            // }
            // self.tags.insert(name.to_string(), self.curr_line);
            
        }
        return *line.unwrap();
    }

    // TODO: return Result<> instead of using bool
    fn eval_line(&mut self, line: &str, line_num: usize) -> bool {
        self.curr_line = line_num;
        let instructions = line.split("//").collect::<Vec<&str>>()[0].replace(",", "");
        let tokens = instructions.split_whitespace().collect::<Vec<&str>>();
        let len = tokens.len();

        // skip empty line
        if len < 1 {
            return false;
        }

        match tokens[0] {
            "add" => {
                if len > 3 {
                    self.rvi_add(
                        tokens[1].to_string(),
                        tokens[2].to_string(),
                        tokens[3].to_string(),
                    );
                    return false;
                } else {
                    self.set_err("expected 3 parameters for add".to_string());
                    return true;
                }
            }
            "addi" => {
                if len > 3 {
                    self.rvi_addi(tokens[1].to_string(), tokens[2].to_string(), tokens[3].to_string());
                    return false;
                } else {
                    self.set_err("expected 3 parameters for addi".to_string());
                    return true;
                }
            }
            "beq" => {
                if len > 3 {
                    let tag = tokens[3].to_string();
                    if self.rvi_beq(tokens[1].to_string(), tokens[2].to_string()) {
                        self.curr_line = self.get_tag_line(tag);
                        // println!("BEQ {}", self.curr_line);
                    }
                    return false;
                } else {
                    self.set_err("expected 3 parameters for beq".to_string());
                    return true;
                }
            }
            _ => {
                /* NOTE: if we find tags add it to the list,
                 * only search when a tag appears on branch/jump instructions
                 *      -> function: jump_to_tag
                 * */

                // is it a tag?
                if self.detect_tag(tokens.clone()) {
                    return false;
                }
                // no tag then is unknown instruction
                else {
                    let msg = format!("unknown instruction: '{}'", tokens[0]);
                    self.set_err(msg);
                    return true;
                }
            }
        }
    }

    fn interpret(&mut self) {
        let binding = self.contents.clone();
        let lines: Vec<_> = binding.lines().collect::<Vec<_>>();
        for i in 0..lines.len() {
            let current = lines[i];
            if self.eval_line(current, i) {
                self.report_err();
                break;
            }
        }
    }
}

fn main() {
    let filename = "./src/example.s";

    let mut interpreter = Interperter::new();
    interpreter.load_file(filename.to_string());

    interpreter.interpret();

    interpreter.show_register("x1");
    interpreter.show_register("x2");
    interpreter.show_register("x3");
}
