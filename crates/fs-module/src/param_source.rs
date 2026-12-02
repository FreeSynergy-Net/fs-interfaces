//! Where the answers of a parameter come from (`source` in `commands.json`): a form of the same module and a scope template.
//!
//! Pattern: Value Object (+ Interpreter für die Vorlage, RFC 6570 Stufe 1) – woher die Optionen eines Feldes kommen; nächstliegend FHIR SDC answerValueSet/x-fhir-query, Abweichung: nur {param}, unkodiert.

/// One piece of a scope template: fixed text or the name of a parameter.
enum Part<'a> {
    Text(&'a str),
    Var(&'a str),
}

/// The source of the answers of a parameter (`"source": {"form": "rows@1.0.0", "scope": "lanes:column:{board}"}`): the host asks the module
/// for the page of `form` with the scope `scope`; the value of an answer is the key of the record, its word is the channel `label`
/// (the same as `select` reads). `scope` is a template (RFC 6570 level 1): `{name}` is the value of the parameter `name` of the SAME
/// command (typed, `default` or filled from `context`). Nearest standard: HL7 FHIR SDC `answerValueSet` / `answerExpression` with
/// `x-fhir-query` (the options come from a query into which values of other fields are put); deviation: only `{param}` instead of
/// `FHIRPath`, and the value is put in UNencoded (a scope is no URI).
///
/// The template is read ONLY here ([`ParamSource::vars`], [`ParamSource::expand`]); a dialog never parses it.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct ParamSource {
    /// The form to read, `name@x.y.z` (e.g. `rows@1.0.0`).
    pub form: String,
    /// The scope template, e.g. `lanes:column:{board}`.
    pub scope: String,
}

impl ParamSource {
    /// A source of `form` with the scope template `scope`.
    pub fn new(form: impl Into<String>, scope: impl Into<String>) -> Self {
        Self {
            form: form.into(),
            scope: scope.into(),
        }
    }

    /// The template in pieces; `None` when it is broken (an open `{`, a `{` in a name, an empty name, a lone `}`).
    fn parts(&self) -> Option<Vec<Part<'_>>> {
        let mut out = Vec::new();
        let mut rest = self.scope.as_str();
        while let Some(open) = rest.find(['{', '}']) {
            if rest.as_bytes()[open] == b'}' {
                return None;
            }
            if open > 0 {
                out.push(Part::Text(&rest[..open]));
            }
            let after = &rest[open + 1..];
            let close = after.find(['{', '}'])?;
            if after.as_bytes()[close] == b'{' || close == 0 {
                return None;
            }
            out.push(Part::Var(&after[..close]));
            rest = &after[close + 1..];
        }
        if !rest.is_empty() {
            out.push(Part::Text(rest));
        }
        Some(out)
    }

    /// `true` when the template is well formed; the reader drops a source whose template is not.
    #[must_use]
    pub fn is_valid(&self) -> bool {
        !self.form.is_empty() && self.parts().is_some()
    }

    /// The names of the parameters the template needs, in order of first use; empty for a broken template.
    #[must_use]
    pub fn vars(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for part in self.parts().unwrap_or_default() {
            if let Part::Var(n) = part {
                if !names.contains(&n) {
                    names.push(n);
                }
            }
        }
        names
    }

    /// The scope with every `{name}` replaced by `value(name)` (unencoded); `None` as soon as one value is missing or empty, or the template is broken.
    pub fn expand<'v>(&self, value: impl Fn(&str) -> Option<&'v str>) -> Option<String> {
        let mut out = String::new();
        for part in self.parts()? {
            match part {
                Part::Text(t) => out.push_str(t),
                Part::Var(n) => out.push_str(value(n).filter(|v| !v.is_empty())?),
            }
        }
        Some(out)
    }
}
