use serde::Deserialize;

use crate::format::{Ser, StructVals};

#[derive(Deserialize, Clone)]
pub struct Defs {
    defs: Vec<Def>,
}

#[derive(Deserialize, Clone)]
pub struct Def {
    temperature: u16,
    rules: Vec<Rule>,
}

#[derive(Deserialize, Clone)]
pub struct Rule {
    humidity: [u16; 2],
    level: String,
}

impl StructVals for Defs {
    fn vals(self) -> Vec<Box<dyn Ser>> {
        vec![Box::new(self.defs)]
    }
}

impl StructVals for Def {
    fn vals(self) -> Vec<Box<dyn Ser>> {
        vec![Box::new(self.temperature), Box::new(self.rules)]
    }
}

impl StructVals for Rule {
    fn vals(self) -> Vec<Box<dyn Ser>> {
        vec![Box::new(self.humidity), Box::new(self.level)]
    }
}

// impl Defs {
//     pub fn serialize(self) -> String {
//         let mut s = String::new();
//         write!(s, "!{}%", self.defs.len()).unwrap();

//         let defs = self.defs.len();
//         for (i, def) in self.defs.into_iter().enumerate() {
//             let rules = def.rules.len();
//             write!(s, "!{rules}%").unwrap();
//             for (i, rule) in def.rules.into_iter().enumerate() {
//                 write!(
//                     s,
//                     "!2%{},{},{}.",
//                     rule.humidity[0], rule.humidity[1], rule.level
//                 )
//                 .unwrap();
//                 if i != rules - 1 {
//                     s.push(',');
//                 }
//             }
//             write!(s, ",{}.", def.temperature).unwrap();
//             if i != defs - 1 {
//                 s.push(',');
//             }
//         }
//         s.push('.');
//         s
//     }
// }

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defs() {
        let def = Defs {
            defs: vec![
                Def {
                    rules: vec![
                        Rule {
                            humidity: [1, 2],
                            level: "hi".to_string(),
                        },
                        Rule {
                            humidity: [3, 2],
                            level: "two".to_string(),
                        },
                        Rule {
                            humidity: [4, 2],
                            level: "three".to_string(),
                        },
                    ],
                    temperature: 12,
                },
                Def {
                    rules: vec![
                        Rule {
                            humidity: [2, 5],
                            level: "eight".to_string(),
                        },
                        Rule {
                            humidity: [5, 2],
                            level: "nine".to_string(),
                        },
                    ],
                    temperature: 21,
                },
            ],
        };
        let def_ser = "
            !
            2%
              ! 3%
                ! 2%1,2,hi   .,
                ! 2%3,2,two  .,
                ! 2%4,2,three.,
              12.,
              ! 2%
                ! 2%2,5,eight.,
                ! 2%5,2,nine .,
              21.
            .";
        assert_eq!(
            def.serialize().unwrap(),
            def_ser.replace(' ', "").replace('\n', "")
        );
    }
}
