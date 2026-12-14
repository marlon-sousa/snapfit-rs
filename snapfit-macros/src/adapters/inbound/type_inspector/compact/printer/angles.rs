//! Adapter: the angle brackets of a type, which open and close generic
//! arguments or a qualified path, or, in an expression, compare or shift.
//! Plays the role of its parent.

use super::super::operator::Operator;
use super::{Context, Frame, Last, Printer};

impl Printer {
    /// A `<` opening generic arguments, after a type's name, `::`, `for` or
    /// the `impl` of an item, or a qualified path; or, after a value in an
    /// expression, a comparison.
    pub(super) fn open_angle(&mut self) {
        let generic = matches!(self.last, Last::Colons | Last::For)
            || (self.context.is_type() && self.last == Last::Word)
            || (matches!(self.context, Context::Item(_)) && self.last == Last::Keyword);
        if !generic && self.after_a_value() {
            return self.write(true, Operator::Lt.as_ref(), Last::Binary);
        }
        let closes_as = match self.last {
            Last::For => Last::BinderEnd,
            _ => Last::CloseAngle,
        };
        let spaced = !generic && self.spaced_as_a_path();
        self.frames.push(Frame::Angle {
            closes_as,
            outer: self.context,
            opened_at: self.position,
        });
        self.context = Context::Type;
        self.write(spaced, Operator::Lt.as_ref(), Last::OpenAngle);
    }

    /// A `>` closing the generic arguments open, or else an operator.
    pub(super) fn close_angle(&mut self) {
        match self.frames.pop() {
            Some(Frame::Angle {
                closes_as, outer, ..
            }) => {
                self.context = outer;
                self.write(false, Operator::Gt.as_ref(), closes_as);
            }
            other => {
                self.frames.extend(other);
                if self.context == Context::Cast {
                    self.context = Context::Expression;
                }
                self.binary(Operator::Gt);
            }
        }
    }

    /// Whether `operator`, such as the `>>` of `Vec<Vec<u8>>` or the `<<`
    /// of `Vec<<A as B>::C>`, opens or closes generic arguments rather than
    /// shifting or comparing, so that each of its marks is written apart.
    pub(super) fn splits(&self, operator: Operator) -> bool {
        match operator.angle_marks().first() {
            Some(Operator::Lt) => !self.after_a_value(),
            Some(_) => self.frames.last().is_some_and(Frame::is_angle),
            None => false,
        }
    }
}
