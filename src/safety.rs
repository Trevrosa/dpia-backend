use serde::Deserialize;

use crate::format::{Ser, StructVals};

#[derive(Deserialize, Clone)]
pub struct Defs {
    pub defs: Vec<Def>,
}

#[derive(Deserialize, Clone)]
pub struct Def {
    pub temperature: u16,
    pub rules: Vec<Rule>,
}

#[derive(Deserialize, Clone)]
pub struct Rule {
    pub humidity: [u16; 2],
    pub level: String,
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
