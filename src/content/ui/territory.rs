//! The Territory page: what a nation owns, holds, cores and claims at the
//! start and after the focuses a player picks, and the nations those
//! focuses ally it with or set it against.

use std::collections::BTreeMap;
use std::sync::Arc;

use eframe::egui::{self, RichText, Vec2};

use super::{Cx, SHARED, statemap};
use crate::content::focus::{self, Focus};
use crate::content::kinds::Kind;
use crate::content::script::Block;
use crate::content::territory::{self, Holdings, Tie, World};

#[derive(Default)]
pub struct TerritoryState {
    tree: usize,
    /// The focuses picked, in the order they were.
    picked: Vec<String>,
    /// Show the map after the picked focuses (else at the start).
    after: bool,
    cache: Option<(u64, u64, String, usize, Arc<Data>)>,
}

struct Data {
    trees: Vec<String>,
    start: World,
    /// Of the tree shown, top to bottom.
    focuses: Vec<Focus>,
    rewards: BTreeMap<String, Block>,
}

const CORE: [u8; 3] = [200, 60, 60];
const CLAIM: [u8; 3] = [225, 170, 60];
const HELD: [u8; 3] = [90, 170, 220];
const LOST: [u8; 3] = [110, 110, 110];

/// The map at the start: owners, cores and occupiers of the map, then every
/// nation's history files.
fn start(cx: &Cx) -> World {
    let f = cx.facts;
    let tag = |n: &u32| f.nations.iter().find(|x| x.id == *n).map(|x| x.tag.clone());
    let mut w = World::default();
    for (s, n) in &f.pixels.state_nation {
        if let Some(t) = tag(n) {
            w.owner.insert(*s, t);
        }
    }
    for (s, ns) in &f.cores {
        w.cores.insert(*s, ns.iter().filter_map(tag).collect());
    }
    for (s, n) in &f.occupiers {
        if let Some(t) = tag(n) {
            w.controller.insert(*s, t);
        }
    }
    for (pkg, p) in &cx.st.packages {
        for (path, file) in &p.files {
            if let (true, Some(s)) = (path.starts_with("history/countries/"), &file.script) {
                let t: String = path["history/countries/".len()..].chars().take(3).collect();
                w.run(&s.root, if crate::modbuild::countries::tag_ok(&t) { &t } else { pkg });
            }
        }
    }
    w
}

fn data(cx: &Cx, tree: usize) -> Data {
    let keys = cx.st.defs_of(Some(cx.pkg), Kind::FocusTree);
    let mut trees = Vec::new();
    let (mut focuses, mut rewards) = (Vec::new(), BTreeMap::new());
    for (i, k) in keys.iter().enumerate() {
        let Some(b) = cx.st.def(k).and_then(|(d, _, s)| d.block(s)) else { continue };
        let t = focus::tree_of(b);
        if i == tree.min(keys.len() - 1) {
            let pos = t.positions();
            focuses = t.focuses.clone();
            focuses.sort_by_key(|f| pos.get(&f.id).map(|&(x, y)| (y, x)).unwrap_or((f.y, f.x)));
            rewards = territory::rewards(b);
        }
        trees.push(t.id);
    }
    Data { trees, start: start(cx), focuses, rewards }
}

fn focus_name(cx: &Cx, id: &str) -> String {
    cx.loc.own(id).map(|x| x.2.clone()).or_else(|| cx.base.and_then(|b| b.loc.get(id)).cloned()).unwrap_or_else(|| crate::content::loc::prettify(id))
}

fn nation_name(cx: &Cx, tag: &str) -> String {
    match cx.facts.nations.iter().find(|n| n.tag == tag) {
        Some(n) => format!("{tag} {}", n.name),
        None => tag.to_string(),
    }
}

pub fn page(ui: &mut egui::Ui, cx: &mut Cx, t: &mut TerritoryState) {
    ui.heading(format!("🗺 Territory of {}", cx.nation.map(|n| format!("{} {}", cx.pkg, n.name)).unwrap_or_else(|| cx.pkg.to_string())));
    if cx.pkg == SHARED {
        ui.label("Territory is a nation's: pick a nation on the left.");
        return;
    }
    ui.label(
        RichText::new("What the nation owns, holds, has cores and claims on: at the start (the map and the history files), and after the focuses you tick (with the focuses they need). Effects are read, not played: every branch of an if counts, and states picked by a trigger other than a core, a claim or a state number are left out.")
            .weak(),
    );
    let key = (cx.st.generation, cx.facts.version, cx.pkg.to_string(), t.tree);
    let d = match &t.cache {
        Some((g, v, p, i, d)) if (*g, *v, p.as_str(), *i) == (key.0, key.1, key.2.as_str(), key.3) => d.clone(),
        _ => {
            let d = Arc::new(data(cx, t.tree));
            t.cache = Some((key.0, key.1, key.2, key.3, d.clone()));
            d
        }
    };
    let me = cx.pkg.to_string();
    let done = territory::path(&d.focuses, &t.picked);
    let mut now = d.start.clone();
    for id in &done {
        if let Some(b) = d.rewards.get(id) {
            now.run(b, &me);
        }
    }
    ui.horizontal(|ui| {
        if d.trees.len() > 1 {
            egui::ComboBox::from_id_salt("terr_tree").selected_text(d.trees.get(t.tree).cloned().unwrap_or_default()).show_ui(ui, |ui| {
                for (i, n) in d.trees.iter().enumerate() {
                    if ui.selectable_value(&mut t.tree, i, n).clicked() {
                        t.picked.clear();
                    }
                }
            });
        }
        ui.selectable_value(&mut t.after, false, "At the start");
        ui.selectable_value(&mut t.after, true, format!("After the focuses ({} done)", done.len()));
        if !t.picked.is_empty() && ui.button("Clear the focuses").clicked() {
            t.picked.clear();
        }
    });
    let w = if t.after { &now } else { &d.start };
    let h = w.of(&me);
    ui.horizontal_top(|ui| {
        // the focuses
        ui.vertical(|ui| {
            ui.set_width(260.0);
            ui.label(RichText::new("Focuses").strong());
            if d.focuses.is_empty() {
                ui.label(RichText::new("no focus tree in this nation's content").weak());
            }
            egui::ScrollArea::vertical().id_salt("terr_focuses").max_height(ui.available_height() - 8.0).show(ui, |ui| {
                for f in &d.focuses {
                    let is_done = done.contains(&f.id);
                    let mut on = t.picked.contains(&f.id);
                    let mut text = RichText::new(focus_name(cx, &f.id));
                    if is_done && !on {
                        text = text.italics();
                    }
                    let excluded = !is_done && f.mutex.iter().any(|m| done.contains(m));
                    let r = ui.add_enabled(!excluded, egui::Checkbox::new(&mut on, text)).on_hover_text(if excluded {
                        format!("{}: a done focus excludes it", f.id)
                    } else if is_done && !t.picked.contains(&f.id) {
                        format!("{}: done, another focus needs it", f.id)
                    } else {
                        f.id.clone()
                    });
                    if r.changed() {
                        if on {
                            t.picked.push(f.id.clone());
                            t.after = true;
                        } else {
                            t.picked.retain(|x| x != &f.id);
                        }
                    }
                }
            });
        });
        // the map and what is on it
        ui.vertical(|ui| {
            let mut paint = BTreeMap::new();
            for &s in h.claims.difference(&h.owned) {
                paint.insert(s, CLAIM);
            }
            for &s in h.cores.difference(&h.owned) {
                paint.insert(s, CORE);
            }
            for &s in h.controlled.difference(&h.owned) {
                paint.insert(s, HELD);
            }
            for &s in h.owned.difference(&h.controlled) {
                paint.insert(s, LOST);
            }
            let own: Vec<u32> = h.owned.iter().chain(paint.keys()).copied().collect();
            let size = Vec2::new(ui.available_width().min(760.0), 440.0);
            statemap::painted(ui, cx, egui::Id::unique("territory_map").with(&me), &own, &[], &paint, size);
            ui.horizontal_wrapped(|ui| {
                let sw = |ui: &mut egui::Ui, c: [u8; 3], l: String| {
                    ui.label(RichText::new("■").color(egui::Color32::from_rgb(c[0], c[1], c[2])));
                    ui.label(l);
                };
                let mine = cx.nation.map(|n| n.colour).unwrap_or([200, 200, 200]);
                sw(ui, mine, format!("owned {}", h.owned.len()));
                sw(ui, LOST, format!("owned, held by another {}", h.owned.difference(&h.controlled).count()));
                sw(ui, HELD, format!("held, not owned {}", h.controlled.difference(&h.owned).count()));
                sw(ui, CORE, format!("core, not owned {}", h.cores.difference(&h.owned).count()));
                sw(ui, CLAIM, format!("claim, not owned {}", h.claims.iter().filter(|s| !h.owned.contains(s) && !h.cores.contains(s)).count()));
            });
            egui::ScrollArea::vertical().id_salt("terr_lists").show(ui, |ui| {
                lists(ui, cx, &h, w, &me, t.after.then(|| d.start.of(&me)).as_ref());
            });
        });
    });
}

fn lists(ui: &mut egui::Ui, cx: &Cx, h: &Holdings, w: &World, me: &str, before: Option<&Holdings>) {
    let states = |set: &mut dyn Iterator<Item = &u32>| set.map(|s| statemap::state_label(cx.facts, *s)).collect::<Vec<_>>().join(", ");
    let row = |ui: &mut egui::Ui, label: &str, text: String| {
        if !text.is_empty() {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(label).strong());
                ui.label(text);
            });
        }
    };
    if let Some(b) = before {
        row(ui, "Gains:", states(&mut h.owned.difference(&b.owned)));
        row(ui, "Loses:", states(&mut b.owned.difference(&h.owned)));
        row(ui, "New cores:", states(&mut h.cores.difference(&b.cores)));
        row(ui, "New claims:", states(&mut h.claims.difference(&b.claims)));
    }
    row(ui, "Cores it does not own:", states(&mut h.cores.difference(&h.owned)));
    row(ui, "Claims:", states(&mut h.claims.difference(&h.owned)));
    let ties = w.ties_of(me);
    let names = |f: &dyn Fn(Tie, bool) -> bool| ties.iter().filter(|(_, t, mine)| f(*t, *mine)).map(|(o, _, _)| nation_name(cx, o)).collect::<Vec<_>>().join(", ");
    row(ui, "Allies:", names(&|t, _| matches!(t, Tie::Faction)));
    row(ui, "Guarantees:", names(&|t, m| t == Tie::Guarantee && m));
    row(ui, "Guaranteed by:", names(&|t, m| t == Tie::Guarantee && !m));
    row(ui, "Subjects:", names(&|t, m| t == Tie::Subject && m));
    row(ui, "Overlord:", names(&|t, m| t == Tie::Subject && !m));
    row(ui, "Wars:", names(&|t, _| t == Tie::War));
    row(ui, "War goals on:", names(&|t, m| t == Tie::Wargoal && m));
    row(ui, "War goals against it:", names(&|t, m| t == Tie::Wargoal && !m));
}
