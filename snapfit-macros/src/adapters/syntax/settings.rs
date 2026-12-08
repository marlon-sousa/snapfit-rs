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
/// brackets, and those inside a `<` that nothing after them closes, so that
/// a stray `<`, such as that of `a < b`, does not swallow the settings after
/// it.
#[derive(Default)]
struct TopLevelCommas {
    angles: AngleDepth,
}

impl TopLevelCommas {
    /// Whether `token`, followed by `after`, separates two settings.
    fn separates(&mut self, token: &TokenTree, after: &[TokenTree]) -> bool {
        let open = self.angles.open;
        self.angles.read(token);
        is_comma(token) && (open == 0 || !AngleDepth::new(open).closes_within(after))
    }
}

/// How many angle brackets are open, read token by token. The `>` of `->`
/// closes none.
#[derive(Default)]
struct AngleDepth {
    open: usize,
    after_joint_dash: bool,
}

impl AngleDepth {
    fn new(open: usize) -> Self {
        Self {
            open,
            after_joint_dash: false,
        }
    }

    fn read(&mut self, token: &TokenTree) {
        let TokenTree::Punct(punct) = token else {
            self.after_joint_dash = false;
            return;
        };
        match punct.as_char() {
            '<' => self.open += 1,
            '>' if !self.after_joint_dash => self.open = self.open.saturating_sub(1),
            _ => {}
        }
        self.after_joint_dash = punct.as_char() == '-' && punct.spacing() == Spacing::Joint;
    }

    /// Whether `tokens` close every bracket open now.
    fn closes_within(mut self, tokens: &[TokenTree]) -> bool {
        tokens.iter().any(|token| self.closed_by(token))
    }

    fn closed_by(&mut self, token: &TokenTree) -> bool {
        self.read(token);
        self.open == 0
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
