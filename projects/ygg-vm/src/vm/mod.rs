use std::collections::BTreeMap;
use std::str::FromStr;
use yggdrasil_error::YggdrasilError;

use yggdrasil_rt::{OutputResult, Regex, State, YggdrasilParser, YggdrasilRule};
use yggdrasil_shared::{ChoiceExpression, ConcatExpression, ExpressionBody, GrammarInfo, GrammarRule, parse_grammar, UnaryExpression, YggdrasilExpression, YggdrasilOperator};

pub struct Kabbalah {
    grammar: GrammarInfo,
    rules: BTreeMap<String, (usize, GrammarRule)>,
}

impl FromStr for Kabbalah {
    type Err = YggdrasilError;

    fn from_str(s: &str) -> Result<Self, YggdrasilError> {
        let mut info = parse_grammar(s)?;
        Ok(Self {
            grammar: info,
            rules: Default::default(),
        })
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Ord, PartialOrd, Hash)]
pub struct DynamicRule {
    index: usize,
}

impl YggdrasilRule for DynamicRule {
    
    
}

type Input<'i> = Box<State<'i, DynamicRule>>;
type Output<'i> = Result<Box<State<'i, DynamicRule>>, Box<State<'i, DynamicRule>>>;

impl Kabbalah {
    pub fn interpreter(&self, input: &str, entry: usize) -> OutputResult<DynamicRule> {
        let (rule, node) = match self.get_rule(entry) {
            Some(s) => { s }
            None => {
                todo!()
            }
        };
        let state = State::new(input);
    }

    fn get_rule(&self, index: usize) -> Option<(DynamicRule, &YggdrasilExpression)> {
        let (key, _) = self.grammar.rules.get_index(index)?;
        let (a, b) = self.rules.get(key)?;
        Some((DynamicRule { index: *a }, &b.body?))
    }

    fn walk_node(&self, state: Input, node: &YggdrasilExpression) -> Output {
        match &node.body {
            ExpressionBody::Ignored => {
                self.walk_ignored(state)
            }

            ExpressionBody::Choice(v) => {
                self.walk_choice(state, v)
            }
            ExpressionBody::Concat(v) => {
                self.walk_concat(state, v)
            }
            ExpressionBody::Unary(v) => {
                self.walk_unary(state, v)
            }

            ExpressionBody::Text(s) => {
                match s.insensitive {
                    true => {
                        state.match_string_exact(&s.text)
                    }
                    false => {
                        state.match_insensitive(&s.text)
                    }
                }
            }
            ExpressionBody::CharacterAny => {
                state.match_char_if(|_| true)
            }
            ExpressionBody::Boolean(v) => {
                match v {
                    true => {
                        state.match_insensitive("true")
                    }
                    false => {
                        state.match_insensitive("false")
                    }
                }
            }
            ExpressionBody::Regex(v) => {
                match Regex::new(&v.raw) {
                    Ok(o) => { state.match_regex(&o) }
                    Err(_) => { todo!() }
                }
            }
            ExpressionBody::Rule(_) => { todo!() }
            ExpressionBody::Call(_) => {todo!()}
            ExpressionBody::CharacterRestOfLine => {todo!()}
            ExpressionBody::CharacterRange(_) => {todo!()}
            ExpressionBody::Integer(_) => {todo!()}
        }
    }
    fn walk_choice(&self, state: Input, choice: &ChoiceExpression) -> Output {
        let (head, rest) = choice.split();
        let out = self.walk_node(state, &head)?;
        for node in rest {
            match self.walk_node(out.clone(), node) {
                Ok(o) => {
                    return Ok(o)
                }
                Err(_) => {continue}
            }
        }
        Err(out)
    }

    fn walk_concat(&self, state: Input, concat: &ConcatExpression) -> Output {
        let (head, rest) = concat.split();
        let mut out = self.walk_node(state, &head)?;
        for node in rest {
            out = self.walk_node(out, node)?
        }
        Ok(out)
    }

    fn walk_unary(&self, state: Input, unary: &UnaryExpression) -> Output {
        let mut out = state;
        for o in &unary.operators {
            match o {
                YggdrasilOperator::Optional => {
                    out = state.optional(|s| self.walk_node(out, s))?
                }
                YggdrasilOperator::Negative => {}
                YggdrasilOperator::Repeats => {
                    out = state.repeat(|s| self.walk_node(out, s))?
                }
                YggdrasilOperator::Repeat1 => {}
                YggdrasilOperator::Boxing => {}
                YggdrasilOperator::RepeatsBetween(_, _) => {}
                YggdrasilOperator::Recursive => {}
            }
        }
        Ok(out)
    }

    /// `(WhiteSpace | Newline)* ==> WhiteSpace* | Newline*`
    fn walk_ignored(&self, state: Input) -> Output {
        for rule in self.grammar.rules.values().filter(| f| f.ignored) {
            todo!()
        }
        todo!()
    }
}