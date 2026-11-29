//! What a nation holds and whom it allies with or fights: the map at the
//! start (owners, occupiers, cores, claims), the effects of the history
//! files, and the effects of the focuses a player picks, played through.
//!
//! shortcut: effects only, triggers are not evaluated: every branch of an
//! `if` or `random_list` counts, `every_…_state` follows only a limit of
//! `is_core_of`, `is_claimed_by` or `state` (another limit skips the block),
//! and `random_…` scopes are skipped (which state is not known). Good enough
//! for a preview; a real evaluator would need the game's triggers.

use std::collections::{BTreeMap, BTreeSet};

use super::script::{Block, Item};

/// A tie between two nations an effect makes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Tie {
    /// `declare_war_on`, a civil war.
    War,
    /// `create_wargoal`: a war it can start.
    Wargoal,
    /// `add_to_faction`: an ally.
    Faction,
    /// `give_guarantee`.
    Guarantee,
    /// `puppet`, `release`: the second is a subject of the first.
    Subject,
}

/// Who holds what. Tags are as written (`TYR`, `event_target:rebels`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct World {
    pub owner: BTreeMap<u32, String>,
    /// Who holds the state, where not its owner.
    pub controller: BTreeMap<u32, String>,
    pub cores: BTreeMap<u32, BTreeSet<String>>,
    pub claims: BTreeMap<u32, BTreeSet<String>>,
    /// (from, tie, to), in the order they came.
    pub ties: Vec<(String, Tie, String)>,
}

/// What one nation has in a [`World`].
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Holdings {
    pub owned: BTreeSet<u32>,
    /// Owned or not: the states it holds.
    pub controlled: BTreeSet<u32>,
    pub cores: BTreeSet<u32>,
    pub claims: BTreeSet<u32>,
}

/// The name a `civil war` gives the other side when it saves none.
pub const REBELS: &str = "(civil war rebels)";

impl World {
    pub fn holder(&self, s: u32) -> Option<&String> {
        self.controller.get(&s).or_else(|| self.owner.get(&s))
    }

    pub fn of(&self, tag: &str) -> Holdings {
        let mut h = Holdings::default();
        for (&s, o) in &self.owner {
            if o == tag {
                h.owned.insert(s);
            }
            if self.holder(s).is_some_and(|c| c == tag) {
                h.controlled.insert(s);
            }
        }
        for (&s, c) in &self.cores {
            if c.contains(tag) {
                h.cores.insert(s);
            }
        }
        for (&s, c) in &self.claims {
            if c.contains(tag) {
                h.claims.insert(s);
            }
        }
        h
    }

    /// The nations `tag` has a tie with: (other, tie, `tag` is the first).
    pub fn ties_of(&self, tag: &str) -> Vec<(String, Tie, bool)> {
        let mut out = Vec::new();
        for (a, t, b) in &self.ties {
            let x = if a == tag {
                (b.clone(), *t, true)
            } else if b == tag {
                (a.clone(), *t, false)
            } else {
                continue;
            };
            if !out.contains(&x) {
                out.push(x);
            }
        }
        out
    }

    fn own(&mut self, s: u32, tag: &str) {
        self.owner.insert(s, tag.to_string());
        self.controller.remove(&s);
    }

    fn tie(&mut self, a: &str, t: Tie, b: &str) {
        if a != b && !b.is_empty() {
            self.ties.push((a.to_string(), t, b.to_string()));
        }
    }

    /// Run the effects of `b` for the country `me` (the ROOT).
    pub fn run(&mut self, b: &Block, me: &str) {
        Walk { w: self, root: me }.block(b, &Scope { country: me.to_string(), prev: me.to_string(), state: None });
    }
}

/// A tag in or out of the cores or claims of a state.
fn mark(m: &mut BTreeMap<u32, BTreeSet<String>>, s: u32, tag: String, on: bool) {
    let set = m.entry(s).or_default();
    if on {
        set.insert(tag);
    } else {
        set.remove(&tag);
    }
}

struct Scope {
    country: String,
    /// The country before it (PREV of a country scope).
    prev: String,
    state: Option<u32>,
}

struct Walk<'a> {
    w: &'a mut World,
    root: &'a str,
}

/// Blocks of triggers or of what is only shown: not effects.
const NOT_EFFECTS: [&str; 10] = ["limit", "trigger", "available", "allowed", "visible", "ai_will_do", "modifier", "effect_tooltip", "custom_effect_tooltip", "prerequisite"];

impl Walk<'_> {
    /// `ROOT`, `THIS`, `PREV`, a tag, `event_target:x`; None for what is not known.
    fn who(&self, v: &str, sc: &Scope) -> Option<String> {
        match v.to_ascii_uppercase().as_str() {
            "ROOT" => Some(self.root.to_string()),
            "THIS" if sc.state.is_none() => Some(sc.country.clone()),
            // in a state the country around it, in a country the one before
            "PREV" => Some(if sc.state.is_some() { sc.country.clone() } else { sc.prev.clone() }),
            "THIS" | "FROM" | "OWNER" | "CONTROLLER" => None,
            _ if v.starts_with("event_target:") => Some(v.to_string()),
            _ if crate::modbuild::countries::tag_ok(v) => Some(v.to_string()),
            _ => None,
        }
    }

    /// The target of `key = X` or `key = { target = X }`.
    fn target(&self, i: &Item, sc: &Scope) -> Option<String> {
        let v = i.text().or_else(|| i.block().and_then(|b| b.atom("target").or_else(|| b.atom("tag"))))?;
        self.who(v, sc)
    }

    fn block(&mut self, b: &Block, sc: &Scope) {
        for i in &b.items {
            self.item(i, sc);
        }
    }

    fn item(&mut self, i: &Item, sc: &Scope) {
        let key = i.key();
        let lower = key.to_ascii_lowercase();
        if NOT_EFFECTS.contains(&lower.as_str()) {
            return;
        }
        let me = sc.country.clone();
        if let Some(s) = sc.state {
            let x = i.text().and_then(|v| self.who(v, sc));
            if let Some(x) = x {
                match lower.as_str() {
                    "transfer_state_to" | "set_state_owner_to" => return self.w.own(s, &x),
                    "set_state_controller_to" => {
                        if self.w.owner.get(&s) == Some(&x) {
                            self.w.controller.remove(&s);
                        } else {
                            self.w.controller.insert(s, x);
                        }
                        return;
                    }
                    "add_core_of" => return mark(&mut self.w.cores, s, x, true),
                    "remove_core_of" => return mark(&mut self.w.cores, s, x, false),
                    "add_claim_by" => return mark(&mut self.w.claims, s, x, true),
                    "remove_claim_by" => return mark(&mut self.w.claims, s, x, false),
                    _ => {}
                }
            }
        } else {
            let num = i.text().and_then(|v| v.parse::<u32>().ok());
            if let Some(s) = num {
                match lower.as_str() {
                    "transfer_state" | "set_state_owner" => return self.w.own(s, &me),
                    "set_state_controller" => {
                        self.w.controller.insert(s, me);
                        return;
                    }
                    "add_state_core" => return mark(&mut self.w.cores, s, me, true),
                    "remove_state_core" => return mark(&mut self.w.cores, s, me, false),
                    "add_state_claim" => return mark(&mut self.w.claims, s, me, true),
                    "remove_state_claim" => return mark(&mut self.w.claims, s, me, false),
                    _ => {}
                }
            }
            match lower.as_str() {
                "annex_country" => {
                    if let Some(x) = self.target(i, sc) {
                        let theirs: Vec<u32> = self.w.owner.iter().filter(|(_, o)| **o == x).map(|(&s, _)| s).collect();
                        for s in theirs {
                            self.w.own(s, &me);
                        }
                    }
                    return;
                }
                "release" | "release_autonomy" | "release_puppet" => {
                    if let Some(x) = self.target(i, sc) {
                        // its cores among our states are its
                        let to: Vec<u32> = self.w.owner.iter().filter(|(s, o)| **o == me && self.w.cores.get(s).is_some_and(|c| c.contains(&x))).map(|(&s, _)| s).collect();
                        for s in to {
                            self.w.own(s, &x);
                        }
                        if lower != "release_puppet" {
                            self.w.tie(&me, Tie::Subject, &x);
                        }
                    }
                    return;
                }
                "puppet" => return self.target(i, sc).into_iter().for_each(|x| self.w.tie(&me, Tie::Subject, &x)),
                "declare_war_on" => return self.target(i, sc).into_iter().for_each(|x| self.w.tie(&me, Tie::War, &x)),
                "create_wargoal" => return self.target(i, sc).into_iter().for_each(|x| self.w.tie(&me, Tie::Wargoal, &x)),
                "add_to_faction" => return self.target(i, sc).into_iter().for_each(|x| self.w.tie(&me, Tie::Faction, &x)),
                "give_guarantee" => return self.target(i, sc).into_iter().for_each(|x| self.w.tie(&me, Tie::Guarantee, &x)),
                "start_civil_war" => {
                    let Some(b) = i.block() else { return };
                    let rebels = b.atom("save_global_event_target_as").or_else(|| b.atom("save_event_target_as")).map(|n| format!("event_target:{n}")).unwrap_or_else(|| REBELS.to_string());
                    for s in b.block("states").map(|x| x.values().filter_map(|v| v.parse::<u32>().ok()).collect::<Vec<_>>()).unwrap_or_default() {
                        if self.w.owner.get(&s) == Some(&me) {
                            self.w.own(s, &rebels);
                        }
                    }
                    self.w.tie(&rebels, Tie::War, &me);
                    return;
                }
                _ => {}
            }
        }
        let Some(b) = i.block() else { return };
        // scopes
        if let Ok(s) = key.parse::<u32>() {
            return self.block(b, &Scope { country: me, prev: sc.prev.clone(), state: Some(s) });
        }
        if let Some(x) = self.who(key, sc).filter(|_| !crate::modbuild::countries::RESERVED_TAGS.contains(&key)) {
            return self.block(b, &Scope { country: x, prev: me, state: None });
        }
        if let Some(kind) = lower.strip_prefix("every_").filter(|k| k.ends_with("state")) {
            let cands: Vec<u32> = match kind {
                "owned_state" => self.w.owner.iter().filter(|(_, o)| **o == me).map(|(&s, _)| s).collect(),
                "controlled_state" => self.w.owner.keys().copied().filter(|&s| self.w.holder(s) == Some(&me)).collect(),
                "core_state" => self.w.cores.iter().filter(|(_, c)| c.contains(&me)).map(|(&s, _)| s).collect(),
                "state" => self.w.owner.keys().copied().collect(),
                _ => return,
            };
            let Some(pick) = self.limit(b.block("limit"), sc) else { return };
            let picked: Vec<u32> = cands.into_iter().filter(|&s| pick(self.w, s)).collect();
            for s in picked {
                self.block(b, &Scope { country: me.clone(), prev: sc.prev.clone(), state: Some(s) });
            }
            return;
        }
        if lower.starts_with("random_") && lower.ends_with("state") || lower.starts_with("any_") {
            return;
        }
        // if, else, hidden_effect, random_list and its branches, …: the same scope
        self.block(b, sc)
    }

    /// The states a limit lets through, for the limits it knows; None for
    /// another limit.
    #[allow(clippy::type_complexity)]
    fn limit(&self, b: Option<&Block>, sc: &Scope) -> Option<Box<dyn Fn(&World, u32) -> bool>> {
        let Some(b) = b else { return Some(Box::new(|_, _| true)) };
        let mut tests: Vec<Box<dyn Fn(&World, u32) -> bool>> = Vec::new();
        for i in &b.items {
            let v = i.text()?;
            match i.key().to_ascii_lowercase().as_str() {
                "is_core_of" => {
                    let x = self.who(v, sc)?;
                    tests.push(Box::new(move |w, s| w.cores.get(&s).is_some_and(|c| c.contains(&x))));
                }
                "is_claimed_by" => {
                    let x = self.who(v, sc)?;
                    tests.push(Box::new(move |w, s| w.claims.get(&s).is_some_and(|c| c.contains(&x))));
                }
                "state" => {
                    let n: u32 = v.parse().ok()?;
                    tests.push(Box::new(move |_, s| s == n));
                }
                _ => return None,
            }
        }
        Some(Box::new(move |w, s| tests.iter().all(|t| t(w, s))))
    }
}

/// The focuses done when a player picks `picked` in that order: each with
/// the focuses it needs (the first of each prerequisite, unless one is done
/// already), and none that a done focus excludes.
pub fn path(focuses: &[super::focus::Focus], picked: &[String]) -> Vec<String> {
    let by: BTreeMap<&str, &super::focus::Focus> = focuses.iter().map(|f| (f.id.as_str(), f)).collect();
    let mut done: Vec<String> = Vec::new();
    fn add(id: &str, by: &BTreeMap<&str, &super::focus::Focus>, done: &mut Vec<String>, depth: usize) -> bool {
        if done.iter().any(|d| d == id) {
            return true;
        }
        let Some(f) = by.get(id) else { return false };
        if depth > 200 || done.iter().any(|d| f.mutex.contains(d) || by.get(d.as_str()).is_some_and(|g| g.mutex.iter().any(|m| m == id))) {
            return false;
        }
        for group in &f.prereq {
            if group.iter().any(|g| done.contains(g)) {
                continue;
            }
            if !group.iter().any(|g| add(g, by, done, depth + 1)) {
                return false;
            }
        }
        done.push(id.to_string());
        true
    }
    for p in picked {
        let mut trial = done.clone();
        if add(p, &by, &mut trial, 0) {
            done = trial;
        }
    }
    done
}

/// The `completion_reward` of each focus of a tree block, by id.
pub fn rewards(tree: &Block) -> BTreeMap<String, Block> {
    tree.blocks("focus")
        .filter_map(|f| Some((f.atom("id")?.to_string(), f.block("completion_reward")?.clone())))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::super::focus::Focus;
    use super::super::script::Script;
    use super::*;

    fn world() -> World {
        let mut w = World::default();
        for (s, o) in [(1, "TYR"), (2, "TYR"), (3, "BOZ"), (4, "BOZ")] {
            w.owner.insert(s, o.into());
        }
        w.cores.insert(2, ["TYR".into(), "TUS".into()].into());
        w
    }

    fn run(w: &mut World, me: &str, text: &str) {
        w.run(&Script::parse(text).root, me);
    }

    #[test]
    fn effects_move_land() {
        let mut w = world();
        run(&mut w, "TYR", "add_state_claim = 3\n3 = { add_core_of = ROOT }\nBOZ = { 4 = { transfer_state_to = PREV } }\nif = { limit = { has_war = no } set_state_controller = 3 }\nlimit = { transfer_state = 4 }\neffect_tooltip = { transfer_state = 3 }");
        let h = w.of("TYR");
        assert_eq!(h.owned, [1, 2].into(), "BOZ = {{ 4 = {{ PREV }} }} is BOZ's own; a limit and a tooltip do nothing");
        assert_eq!((h.claims, h.cores, h.controlled), ([3].into(), [2, 3].into(), [1, 2, 3].into()));
        run(&mut w, "TYR", "4 = { transfer_state_to = ROOT }\nannex_country = { target = BOZ }");
        assert_eq!(w.of("TYR").owned, [1, 2, 3, 4].into());
        assert!(w.of("BOZ").owned.is_empty() && w.controller.is_empty());
        // release: its cores go; rebels: in their cores, at war
        run(&mut w, "TYR", "release = TUS");
        assert_eq!((w.of("TUS").owned, w.ties_of("TUS")), ([2].into(), vec![("TYR".into(), Tie::Subject, false)]));
        let mut w = world();
        run(&mut w, "TYR", "every_owned_state = { limit = { is_core_of = TUS } transfer_state_to = TUS }\nTUS = { declare_war_on = { target = PREV type = annex_everything } }\nevery_owned_state = { limit = { has_war = yes } transfer_state_to = BOZ }");
        assert_eq!((w.of("TUS").owned, w.of("TYR").owned), ([2].into(), [1].into()), "an unknown limit skips the block");
        assert_eq!(w.ties_of("TYR"), vec![("TUS".into(), Tie::War, false)]);
    }

    #[test]
    fn ties_and_civil_wars() {
        let mut w = world();
        run(&mut w, "TYR", "add_to_faction = BOZ\ncreate_wargoal = { type = annex_everything target = SWI }\ngive_guarantee = BOZ\nstart_civil_war = { ideology = fascism states = { 2 3 } save_global_event_target_as = reds }");
        assert_eq!(
            w.ties_of("TYR"),
            vec![("BOZ".into(), Tie::Faction, true), ("SWI".into(), Tie::Wargoal, true), ("BOZ".into(), Tie::Guarantee, true), ("event_target:reds".into(), Tie::War, false)]
        );
        assert_eq!(w.of("event_target:reds").owned, [2].into(), "only its own states go");
    }

    fn f(id: &str, prereq: &[&[&str]], mutex: &[&str]) -> Focus {
        let s = Script::parse(&format!("id = {id}"));
        let mut x = super::super::focus::focus_of(&s.root, 0..0, false).unwrap();
        x.prereq = prereq.iter().map(|g| g.iter().map(|s| s.to_string()).collect()).collect();
        x.mutex = mutex.iter().map(|s| s.to_string()).collect();
        x
    }

    #[test]
    fn focus_paths() {
        let fs = vec![f("a", &[], &[]), f("b", &[&["a"]], &["c"]), f("c", &[&["a"]], &["b"]), f("d", &[&["b", "c"]], &[])];
        let p = |picked: &[&str]| path(&fs, &picked.iter().map(|s| s.to_string()).collect::<Vec<_>>());
        assert_eq!(p(&["d"]), ["a", "b", "d"], "the first of each prerequisite");
        assert_eq!(p(&["c", "d"]), ["a", "c", "d"], "one done already counts");
        assert_eq!(p(&["b", "c"]), ["a", "b"], "c excludes b");
        assert_eq!(p(&["x"]), Vec::<String>::new());
        let tree = Script::parse("focus = { id = a completion_reward = { add_state_core = 3 } }\nfocus = { id = b }");
        assert_eq!(rewards(&tree.root).keys().collect::<Vec<_>>(), ["a"]);
    }
}
