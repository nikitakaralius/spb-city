//! Оставляет от шейдера только ветки `#if`, которые войдут в сборку.

use std::collections::HashSet;

fn is_true(condition: &str, defined: &HashSet<String>) -> bool {
    condition.split("||").any(|any| {
        any.split("&&").all(|term| {
            let term = term.trim();
            let (wanted, term) = term.strip_prefix('!').map_or((true, term), |rest| (false, rest));
            let name = term.trim().trim_start_matches("defined").trim_matches(['(', ')', ' ']);
            defined.contains(name) == wanted
        })
    })
}

struct Branch {
    outer: bool,
    taken: bool,
    active: bool,
}

pub fn resolve(source: &str) -> String {
    let mut defined = HashSet::new();
    let mut branches: Vec<Branch> = Vec::new();
    let mut kept = String::new();
    for line in source.lines() {
        let active = branches.last().is_none_or(|branch| branch.active);
        let trimmed = line.trim_start();
        let (directive, rest) = trimmed.split_once(char::is_whitespace).unwrap_or((trimmed, ""));
        let opened = match directive {
            "#ifdef" => Some(defined.contains(rest.trim())),
            "#ifndef" => Some(!defined.contains(rest.trim())),
            "#if" => Some(is_true(rest, &defined)),
            _ => None,
        };
        if let Some(holds) = opened {
            branches.push(Branch { outer: active, taken: holds, active: active && holds });
            continue;
        }
        match directive {
            "#elif" | "#else" => {
                let branch = branches.last_mut().expect("#else без #if");
                let holds = !branch.taken && (directive == "#else" || is_true(rest, &defined));
                branch.active = branch.outer && holds;
                branch.taken |= holds;
            }
            "#endif" => {
                branches.pop().expect("#endif без #if");
            }
            _ if !active => {}
            _ => {
                if directive == "#define" {
                    let name = rest.split(|c: char| !c.is_alphanumeric() && c != '_').next().unwrap_or("");
                    defined.insert(name.to_owned());
                }
                kept.push_str(line);
                kept.push('\n');
            }
        }
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::resolve;

    #[test]
    fn resolve_defined_name_keeps_first_branch() {
        let kept = resolve("#define A\n#ifdef A\none\n#else\ntwo\n#endif");

        assert_eq!(kept, "#define A\none\n");
    }

    #[test]
    fn resolve_unknown_name_keeps_else_branch() {
        let kept = resolve("#ifdef A\none\n#elif defined(B)\ntwo\n#else\nthree\n#endif");

        assert_eq!(kept, "three\n");
    }

    #[test]
    fn resolve_nested_in_dead_branch_keeps_nothing() {
        let kept = resolve("#ifdef A\n#ifndef B\none\n#else\ntwo\n#endif\n#endif");

        assert_eq!(kept, "");
    }

    #[test]
    fn resolve_combined_condition_reads_every_term() {
        let kept = resolve("#define A\n#if !defined(B)&&defined(A)\none\n#endif");

        assert_eq!(kept, "#define A\none\n");
    }
}
