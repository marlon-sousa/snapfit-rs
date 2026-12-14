//! Adapter: the operators of a type or a value, each written with the
//! spaces a person writes around it. Plays the role of its parent.

use super::super::operator::Operator;
use super::{Context, Frame, Last, Printer, Reads};

impl Printer {
    pub(super) fn op(&mut self, operator: Operator) {
        self.context = self.context.at(operator);
        let text = operator.as_ref();
        if self.comparisons.contains(&self.position) {
            return self.write(true, text, Last::Binary);
        }
        match operator {
            Operator::Comma | Operator::Colon | Operator::Semi => {
                self.write(false, text, Last::Separator);
            }
            Operator::PathSep => self.write(self.spaced_as_a_path(), text, Last::Colons),
            angles if self.splits(angles) => {
                for mark in angles.angle_marks() {
                    self.op(*mark);
                }
            }
            Operator::Lt => self.open_angle(),
            Operator::Gt => self.close_angle(),
            Operator::Or => self.bar(),
            Operator::OrOr if !self.after_a_value() => {
                self.write(self.spaced_as_a_word(), text, Last::Binary);
            }
            Operator::Not if self.last == Last::Word => self.write(false, text, Last::Bang),
            Operator::Question if self.follows_a_word() => self.question_mark(),
            Operator::And | Operator::AndAnd | Operator::Star | Operator::Minus
                if !self.follows_a_word() =>
            {
                self.write(self.spaced_as_a_word(), text, Last::Prefix);
            }
            Operator::Not | Operator::Question if !self.after_a_value() => {
                self.write(self.spaced_as_a_word(), text, Last::Prefix);
            }
            Operator::Pound => {
                self.write(self.spaced_as_a_word(), text, Last::Prefix);
            }
            Operator::Dot => self.write(false, text, Last::Joiner),
            Operator::DotDot | Operator::DotDotDot | Operator::DotDotEq => {
                let spaced = matches!(
                    self.last,
                    Last::Separator | Last::Binary | Last::Keyword | Last::For
                );
                self.write(spaced, text, Last::Joiner);
            }
            _ => self.binary(operator),
        }
    }

    /// `operator` written as a binary operator, which, unless it also
    /// joins types, as the `+` of bounds does, makes a type's print a
    /// value's.
    pub(super) fn binary(&mut self, operator: Operator) {
        if self.context.is_type() && !operator.joins_types() {
            self.reads = Reads::AsOnlyAValueCould;
        }
        self.write(true, operator.as_ref(), Last::Binary);
    }

    /// A `?` after a value, which passes its error on, and which no type
    /// has after a word or a group.
    fn question_mark(&mut self) {
        if self.context.is_type() {
            self.reads = Reads::AsOnlyAValueCould;
        }
        self.write(false, Operator::Question.as_ref(), Last::Group);
    }

    /// A `|`: the end of a closure's parameters, their start where no value
    /// comes before it in an expression, or else an operator.
    fn bar(&mut self) {
        let text = Operator::Or.as_ref();
        match self.frames.pop() {
            Some(Frame::ClosureParameters { outer }) => {
                self.context = outer;
                self.write(false, text, Last::Binary);
            }
            other => {
                self.frames.extend(other);
                if self.context.opens_closures() && !self.after_a_value() {
                    self.frames.push(Frame::ClosureParameters {
                        outer: self.context,
                    });
                    self.context = Context::Type;
                    self.write(self.spaced_as_a_word(), text, Last::Prefix);
                } else {
                    self.binary(Operator::Or);
                }
            }
        }
    }
}
