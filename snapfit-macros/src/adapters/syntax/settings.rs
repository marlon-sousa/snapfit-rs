//! Adapter: the settings of an attribute, as the user wrote them between its
//! parentheses, which both adapters read. Plays the role of its parent.

use proc_macro2::{Delimiter, Spacing, TokenStream, TokenTree};

/// The settings of an attribute, split at the commas between them, so that
/// one that is no `name = value` a `syn::Meta` reads, such as
/// `remote = other::Store<u32, u64>`, leaves the others readable. A comma
/// between angle brackets, such as that one, is inside a setting. A trailing
/// comma ends the last setting; any other comma leaves one, even empty,
/// after it. A setting a `macro_rules!` passed as one `$setting:meta` is
/// taken out of its invisible group, so that it is underlined where the
/// user wrote it, not inside the macro.
pub(crate) fn settings(args: &TokenStream) -> Vec<TokenStream> {
    let tokens: Vec<TokenTree> = args.clone().into_iter().collect();
    let written = match tokens.split_last() {
        None => return Vec::new(),
        Some((last, rest)) if is_comma(last) => rest,
        Some(_) => &tokens,
    };
    split(written).into_iter().map(ungrouped).collect()
}

/// `tokens` split at each comma that separates two settings.
fn split(tokens: &[TokenTree]) -> Vec<&[TokenTree]> {
    let mut commas = TopLevelCommas::default();
    let separator = tokens
        .iter()
        .enumerate()
        .position(|(index, token)| commas.separates(token, after(tokens, index)));
    match separator.and_then(|index| tokens.split_at_checked(index)) {
        Some((setting, [_comma, rest @ ..])) => {
            std::iter::once(setting).chain(split(rest)).collect()
        }
        _ => vec![tokens],
    }
}

/// The tokens after the one at `index`.
fn after(tokens: &[TokenTree], index: usize) -> &[TokenTree] {
    tokens.get(index + 1..).unwrap_or_default()
}

/// Which commas, read in order, separate settings: those outside angle
/// brackets, and, so that a stray `<` in one setting does not swallow the
/// rest, one followed by a setting's name and its `=` or its parentheses.
/// The `>` of `->` closes no bracket.
#[derive(Default)]
struct TopLevelCommas {
    open_angles: usize,
    after_joint_dash: bool,
}

impl TopLevelCommas {
    /// Whether `token`, followed by `after`, separates two settings.
    fn separates(&mut self, token: &TokenTree, after: &[TokenTree]) -> bool {
        let TokenTree::Punct(punct) = token else {
            self.after_joint_dash = false;
            return false;
        };
        let separates = match punct.as_char() {
            '<' => {
                self.open_angles += 1;
                false
            }
            '>' if !self.after_joint_dash => {
                self.open_angles = self.open_angles.saturating_sub(1);
                false
            }
            ',' => self.open_angles == 0 || starts_setting(after),
            _ => false,
        };
        self.after_joint_dash = punct.as_char() == '-' && punct.spacing() == Spacing::Joint;
        separates
    }
}

/// Whether `tokens` start with a setting's name and its `=` or its parentheses.
fn starts_setting(tokens: &[TokenTree]) -> bool {
    match tokens {
        [TokenTree::Ident(_), TokenTree::Punct(punct), ..] => punct.as_char() == '=',
        [TokenTree::Ident(_), TokenTree::Group(group), ..] => {
            group.delimiter() == Delimiter::Parenthesis
        }
        _ => false,
    }
}

/// `setting`, or what it holds when it is one invisible group.
fn ungrouped(setting: &[TokenTree]) -> TokenStream {
    match setting {
        [TokenTree::Group(group)] if group.delimiter() == Delimiter::None => group.stream(),
        _ => setting.iter().cloned().collect(),
    }
}

fn is_comma(token: &TokenTree) -> bool {
    matches!(token, TokenTree::Punct(punct) if punct.as_char() == ',')
}

#[cfg(test)]
mod tests;
