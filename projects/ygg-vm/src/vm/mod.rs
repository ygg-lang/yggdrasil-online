use std::collections::BTreeMap;
use std::str::FromStr;
use yggdrasil_core::optimize::{InsertIgnore, RefineRules};
use yggdrasil_core::{ChoiceExpression, ConcatExpression, ExpressionKind, GrammarInfo, GrammarRule, UnaryExpression, YggdrasilANTLR, YggdrasilExpression, YggdrasilOperator};
use yggdrasil_rt::{OutputResult, Regex, State, YggdrasilParser, YggdrasilRule};

pub struct Kabbalah {
    grammar: GrammarInfo,
    rules: BTreeMap<String, (usize, GrammarRule)>,
}

impl FromStr for Kabbalah {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut info = YggdrasilANTLR::parse(s).expect("fail");
        info = InsertIgnore::default().optimize(&info).unwrap();
        info = RefineRules::default().optimize(&info).unwrap();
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
    fn all_rules() -> &'static [Self] {
        &[]
    }

    fn is_ignore(&self) -> bool {
        false
    }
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
        match &node.kind {
            ExpressionKind::Ignored => {
                self.walk_ignored(state)
            }
            ExpressionKind::Function(_) => { todo!() }
            ExpressionKind::Choice(v) => {
                self.walk_choice(state, v)
            }
            ExpressionKind::Concat(v) => {
                self.walk_concat(state, v)
            }
            ExpressionKind::Unary(v) => {
                self.walk_unary(state, v)
            }
            ExpressionKind::Rule(_) => { todo!() }
            ExpressionKind::Text(s) => {
                match s.insensitive {
                    true => {
                        state.match_string_exact(&s.text)
                    }
                    false => {
                        state.match_insensitive(&s.text)
                    }
                }
            }
            ExpressionKind::CharacterAny => {
                state.match_char_if(|_| true)
            }
            ExpressionKind::Boolean(v) => {
                match v {
                    true => {
                        state.match_insensitive("true")
                    }
                    false => {
                        state.match_insensitive("false")
                    }
                }
            }
            ExpressionKind::Regex(v) => {
                match Regex::new(&v.raw) {
                    Ok(o) => { state.match_regex(&o) }
                    Err(_) => { todo!() }
                }
            }
            ExpressionKind::Data(_) => { unreachable!() }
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

                YggdrasilOperator::Repeats => {}
                YggdrasilOperator::Repeat1 => {}
                YggdrasilOperator::Boxing => {}
                YggdrasilOperator::RepeatsBetween(_, _) => {}
                YggdrasilOperator::Remark => {}
                YggdrasilOperator::Recursive => {}
            }
        }
        Ok(out)
    }


    fn walk_ignored(&self, state: Input) -> Output {
        todo!()
    }
}