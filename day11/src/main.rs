fn main() {
    tracing_subscriber::fmt::init();
    let infile = std::env::args()
        .nth(1)
        .expect("Provide input file as an argument");
    let contents = std::fs::read_to_string(infile).expect("Failed to read file");
    let assignments = parse::assignments(&contents).expect("Failed to parse");
    let mut accumulator = 2026;
    for assignment in assignments {
        assignment.process(&mut accumulator);
    }
    println!("Part 1: {accumulator}");
}

#[derive(Debug, PartialEq, Eq)]
enum Argument {
    Accumulator,
    Integer(i64),
}

#[derive(Debug, PartialEq, Eq)]
enum Operation {
    Add,
    Sub,
}

#[derive(Debug, PartialEq, Eq)]
struct Statement {
    first: Argument,
    second: Argument,
    operation: Operation,
}

impl Statement {
    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn process(&self, accumulator: i64) -> i64 {
        let first = match self.first {
            Argument::Accumulator => accumulator,
            Argument::Integer(val) => val,
        };
        let second = match self.second {
            Argument::Accumulator => accumulator,
            Argument::Integer(val) => val,
        };

        match self.operation {
            Operation::Add => first + second,
            Operation::Sub => first - second,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Condition {
    Less(i64),
    Greater(i64),
}

impl Condition {
    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn satisified(&self, accumulator: i64) -> bool {
        match self {
            Condition::Less(val) => &accumulator < val,
            Condition::Greater(val) => &accumulator > val,
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Instruction {
    statement: Statement,
    condition: Option<Condition>,
}

impl Instruction {
    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn process(&self, accumulator: i64) -> i64 {
        if let Some(condition) = self.condition.as_ref()
            && !condition.satisified(accumulator)
        {
            return accumulator;
        };
        self.statement.process(accumulator)
    }
}

#[derive(Debug, PartialEq, Eq)]
struct Assignment {
    target: Argument,
    instruction: Instruction,
}

impl Assignment {
    #[tracing::instrument(ret, skip(self), level = "debug")]
    fn process(&self, accumulator: &mut i64) -> i64 {
        *accumulator = self.instruction.process(*accumulator);
        *accumulator
    }
}

mod parse {
    use super::*;
    use nom::{
        IResult, Parser,
        branch::alt,
        bytes::complete::tag,
        character::complete::{char, i64, line_ending, space1},
        combinator::opt,
        multi::many1,
        sequence::{preceded, separated_pair, terminated},
    };

    pub fn assignments(input: &str) -> anyhow::Result<Vec<Assignment>> {
        many1(terminated(assignment, line_ending))
            .parse(input)
            .map_err(|e| e.to_owned().into())
            .map(|(_, assignments)| assignments)
    }

    fn assignment(input: &str) -> IResult<&str, Assignment> {
        separated_pair(argument, tag(" = "), instruction)
            .map(|(target, instruction)| Assignment {
                target,
                instruction,
            })
            .parse(input)
    }

    fn instruction(input: &str) -> IResult<&str, Instruction> {
        (statement, opt(preceded(space1, condition)))
            .map(|(statement, condition)| Instruction {
                statement,
                condition,
            })
            .parse(input)
    }

    fn statement(input: &str) -> IResult<&str, Statement> {
        (argument, space1, operation, space1, argument)
            .map(|(first, _, operation, _, second)| Statement {
                first,
                second,
                operation,
            })
            .parse(input)
    }

    fn operation(input: &str) -> IResult<&str, Operation> {
        alt((
            char('+').map(|_| Operation::Add),
            char('-').map(|_| Operation::Sub),
        ))
        .parse(input)
    }

    fn argument(input: &str) -> IResult<&str, Argument> {
        alt((
            tag("acc").map(|_| Argument::Accumulator),
            i64.map(Argument::Integer),
        ))
        .parse(input)
    }

    fn condition(input: &str) -> IResult<&str, Condition> {
        preceded(
            tag("if acc "),
            alt((
                preceded(tag("< "), i64).map(Condition::Less),
                preceded(tag("> "), i64).map(Condition::Greater),
            )),
        )
        .parse(input)
    }
}

#[cfg(test)]
mod test {
    use super::*;

    const INPUT: &str = "acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";
    #[test]
    fn test_parse() {
        _ = tracing_subscriber::fmt::try_init();
        let assignments = parse::assignments(INPUT).expect("Failed to parse");
        assert_eq!(assignments.len(), 12);
        assert_eq!(
            assignments[0],
            Assignment {
                target: Argument::Accumulator,
                instruction: Instruction {
                    statement: Statement {
                        first: Argument::Accumulator,
                        operation: Operation::Add,
                        second: Argument::Integer(48)
                    },
                    condition: Some(Condition::Less(460))
                }
            }
        );
        assert_eq!(
            assignments[1],
            Assignment {
                target: Argument::Accumulator,
                instruction: Instruction {
                    statement: Statement {
                        first: Argument::Integer(1538),
                        operation: Operation::Sub,
                        second: Argument::Accumulator
                    },
                    condition: None
                }
            }
        );
    }

    #[test]
    fn test_process_individual() {
        _ = tracing_subscriber::fmt::try_init();
        let assignment = Assignment {
            target: Argument::Accumulator,
            instruction: Instruction {
                statement: Statement {
                    first: Argument::Accumulator,
                    operation: Operation::Add,
                    second: Argument::Integer(48),
                },
                condition: Some(Condition::Less(460)),
            },
        };
        assert_eq!(assignment.process(&mut 50), 98);
        assert_eq!(assignment.process(&mut 459), 507);
        assert_eq!(assignment.process(&mut 460), 460);
        assert_eq!(assignment.process(&mut 1500), 1500);

        let assignment = Assignment {
            target: Argument::Accumulator,
            instruction: Instruction {
                statement: Statement {
                    first: Argument::Integer(2109),
                    operation: Operation::Sub,
                    second: Argument::Accumulator,
                },
                condition: Some(Condition::Greater(1055)),
            },
        };
        assert_eq!(assignment.process(&mut 500), 500);
        assert_eq!(assignment.process(&mut 1055), 1055);
        assert_eq!(assignment.process(&mut 5000), -2891);

        let assignment = Assignment {
            target: Argument::Accumulator,
            instruction: Instruction {
                statement: Statement {
                    first: Argument::Accumulator,
                    operation: Operation::Add,
                    second: Argument::Integer(-359),
                },
                condition: None,
            },
        };
        assert_eq!(assignment.process(&mut 500), 141);
    }

    #[test]
    fn test_process_example() {
        _ = tracing_subscriber::fmt::try_init();
        let assignments = parse::assignments(INPUT).expect("Failed to parse");
        let mut accumulator = 2026;
        for assignment in assignments {
            assignment.process(&mut accumulator);
        }
        assert_eq!(accumulator, 3545);
    }
}
