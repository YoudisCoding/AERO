use std::collections::{BinaryHeap, HashMap, HashSet, LinkedList, VecDeque};
use std::fs;
use std::os::raw::c_char;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::{Mutex, OnceLock};

use crate::{alloc_cstr, cstr_to_str};

static NEXT_HANDLE: AtomicI64 = AtomicI64::new(1);

fn fresh_id() -> i64 {
    NEXT_HANDLE.fetch_add(1, Ordering::Relaxed)
}

// ============================================================================
// 1. COLLECTIONS: HashMap, HashSet, Queue, Stack, LinkedList, BinaryHeap
// ============================================================================

static MAPS: OnceLock<Mutex<HashMap<i64, HashMap<String, String>>>> = OnceLock::new();
static SETS: OnceLock<Mutex<HashMap<i64, HashSet<String>>>> = OnceLock::new();
static QUEUES: OnceLock<Mutex<HashMap<i64, VecDeque<i64>>>> = OnceLock::new();
static STACKS: OnceLock<Mutex<HashMap<i64, Vec<i64>>>> = OnceLock::new();
static LISTS: OnceLock<Mutex<HashMap<i64, LinkedList<i64>>>> = OnceLock::new();
static HEAPS: OnceLock<Mutex<HashMap<i64, BinaryHeap<i64>>>> = OnceLock::new();

fn maps() -> &'static Mutex<HashMap<i64, HashMap<String, String>>> {
    MAPS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn sets() -> &'static Mutex<HashMap<i64, HashSet<String>>> {
    SETS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn queues() -> &'static Mutex<HashMap<i64, VecDeque<i64>>> {
    QUEUES.get_or_init(|| Mutex::new(HashMap::new()))
}
fn stacks() -> &'static Mutex<HashMap<i64, Vec<i64>>> {
    STACKS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn lists() -> &'static Mutex<HashMap<i64, LinkedList<i64>>> {
    LISTS.get_or_init(|| Mutex::new(HashMap::new()))
}
fn heaps() -> &'static Mutex<HashMap<i64, BinaryHeap<i64>>> {
    HEAPS.get_or_init(|| Mutex::new(HashMap::new()))
}

#[no_mangle]
pub extern "C" fn aero_col_map_new() -> i64 {
    let id = fresh_id();
    maps().lock().unwrap().insert(id, HashMap::new());
    id
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_map_set(id: i64, k: *const c_char, v: *const c_char) {
    if let Some(m) = maps().lock().unwrap().get_mut(&id) {
        m.insert(cstr_to_str(k).to_string(), cstr_to_str(v).to_string());
    }
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_map_get(id: i64, k: *const c_char) -> *mut c_char {
    let key = cstr_to_str(k);
    let val = maps()
        .lock()
        .unwrap()
        .get(&id)
        .and_then(|m| m.get(key))
        .cloned()
        .unwrap_or_default();
    alloc_cstr(&val)
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_map_has(id: i64, k: *const c_char) -> bool {
    let key = cstr_to_str(k);
    maps()
        .lock()
        .unwrap()
        .get(&id)
        .is_some_and(|m| m.contains_key(key))
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_map_remove(id: i64, k: *const c_char) -> bool {
    let key = cstr_to_str(k);
    maps()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|m| m.remove(key))
        .is_some()
}
#[no_mangle]
pub extern "C" fn aero_col_map_len(id: i64) -> i64 {
    maps().lock().unwrap().get(&id).map(|m| m.len() as i64).unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn aero_col_map_free(id: i64) {
    maps().lock().unwrap().remove(&id);
}

#[no_mangle]
pub extern "C" fn aero_col_set_new() -> i64 {
    let id = fresh_id();
    sets().lock().unwrap().insert(id, HashSet::new());
    id
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_set_add(id: i64, v: *const c_char) {
    if let Some(s) = sets().lock().unwrap().get_mut(&id) {
        s.insert(cstr_to_str(v).to_string());
    }
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_set_has(id: i64, v: *const c_char) -> bool {
    sets()
        .lock()
        .unwrap()
        .get(&id)
        .is_some_and(|s| s.contains(cstr_to_str(v)))
}
#[no_mangle]
pub unsafe extern "C" fn aero_col_set_remove(id: i64, v: *const c_char) -> bool {
    sets()
        .lock()
        .unwrap()
        .get_mut(&id)
        .is_some_and(|s| s.remove(cstr_to_str(v)))
}
#[no_mangle]
pub extern "C" fn aero_col_set_len(id: i64) -> i64 {
    sets().lock().unwrap().get(&id).map(|s| s.len() as i64).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_col_queue_new() -> i64 {
    let id = fresh_id();
    queues().lock().unwrap().insert(id, VecDeque::new());
    id
}
#[no_mangle]
pub extern "C" fn aero_col_queue_push(id: i64, val: i64) {
    if let Some(q) = queues().lock().unwrap().get_mut(&id) {
        q.push_back(val);
    }
}
#[no_mangle]
pub extern "C" fn aero_col_queue_pop(id: i64) -> i64 {
    queues()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|q| q.pop_front())
        .unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn aero_col_queue_len(id: i64) -> i64 {
    queues().lock().unwrap().get(&id).map(|q| q.len() as i64).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_col_stack_new() -> i64 {
    let id = fresh_id();
    stacks().lock().unwrap().insert(id, Vec::new());
    id
}
#[no_mangle]
pub extern "C" fn aero_col_stack_push(id: i64, val: i64) {
    if let Some(s) = stacks().lock().unwrap().get_mut(&id) {
        s.push(val);
    }
}
#[no_mangle]
pub extern "C" fn aero_col_stack_pop(id: i64) -> i64 {
    stacks()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|s| s.pop())
        .unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn aero_col_stack_len(id: i64) -> i64 {
    stacks().lock().unwrap().get(&id).map(|s| s.len() as i64).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_col_list_new() -> i64 {
    let id = fresh_id();
    lists().lock().unwrap().insert(id, LinkedList::new());
    id
}
#[no_mangle]
pub extern "C" fn aero_col_list_push_back(id: i64, val: i64) {
    if let Some(l) = lists().lock().unwrap().get_mut(&id) {
        l.push_back(val);
    }
}
#[no_mangle]
pub extern "C" fn aero_col_list_push_front(id: i64, val: i64) {
    if let Some(l) = lists().lock().unwrap().get_mut(&id) {
        l.push_front(val);
    }
}
#[no_mangle]
pub extern "C" fn aero_col_list_pop_front(id: i64) -> i64 {
    lists()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|l| l.pop_front())
        .unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn aero_col_list_len(id: i64) -> i64 {
    lists().lock().unwrap().get(&id).map(|l| l.len() as i64).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_col_heap_new() -> i64 {
    let id = fresh_id();
    heaps().lock().unwrap().insert(id, BinaryHeap::new());
    id
}
#[no_mangle]
pub extern "C" fn aero_col_heap_push(id: i64, val: i64) {
    if let Some(h) = heaps().lock().unwrap().get_mut(&id) {
        h.push(val);
    }
}
#[no_mangle]
pub extern "C" fn aero_col_heap_pop(id: i64) -> i64 {
    heaps()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|h| h.pop())
        .unwrap_or(0)
}
#[no_mangle]
pub extern "C" fn aero_col_heap_len(id: i64) -> i64 {
    heaps().lock().unwrap().get(&id).map(|h| h.len() as i64).unwrap_or(0)
}

// ============================================================================
// 2. JSON PARSER & BUILDER (Zero external dependencies)
// ============================================================================

#[derive(Clone)]
enum JsonVal {
    Str(String),
    Int(i64),
}

static JSON_OBJS: OnceLock<Mutex<HashMap<i64, Vec<(String, JsonVal)>>>> = OnceLock::new();

fn json_objs() -> &'static Mutex<HashMap<i64, Vec<(String, JsonVal)>>> {
    JSON_OBJS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn find_json_value_slice<'a>(json: &'a str, key: &str) -> Option<&'a str> {
    let needle = format!("\"{}\"", key);
    let mut search_from = 0;
    while let Some(rel) = json[search_from..].find(&needle) {
        let after_key = &json[search_from + rel + needle.len()..];
        let trimmed = after_key.trim_start();
        if let Some(rest) = trimmed.strip_prefix(':') {
            return Some(rest.trim_start());
        }
        search_from += rel + needle.len();
    }
    None
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_parse_valid(text: *const c_char) -> bool {
    let t = cstr_to_str(text).trim();
    if t.is_empty() {
        return false;
    }
    let starts_ok = (t.starts_with('{') && t.ends_with('}'))
        || (t.starts_with('[') && t.ends_with(']'));
    if !starts_ok {
        return false;
    }
    let mut depth_brace = 0i32;
    let mut depth_brack = 0i32;
    let mut in_str = false;
    let mut esc = false;
    for ch in t.chars() {
        if in_str {
            if esc {
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                in_str = false;
            }
            continue;
        }
        match ch {
            '"' => in_str = true,
            '{' => depth_brace += 1,
            '}' => depth_brace -= 1,
            '[' => depth_brack += 1,
            ']' => depth_brack -= 1,
            _ => {}
        }
        if depth_brace < 0 || depth_brack < 0 {
            return false;
        }
    }
    !in_str && depth_brace == 0 && depth_brack == 0
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_get_string(json: *const c_char, key: *const c_char) -> *mut c_char {
    let j = cstr_to_str(json);
    let k = cstr_to_str(key);
    let Some(val) = find_json_value_slice(j, k) else {
        return alloc_cstr("");
    };
    if let Some(rest) = val.strip_prefix('"') {
        let mut out = String::new();
        let mut esc = false;
        for ch in rest.chars() {
            if esc {
                match ch {
                    'n' => out.push('\n'),
                    't' => out.push('\t'),
                    '"' => out.push('"'),
                    '\\' => out.push('\\'),
                    other => out.push(other),
                }
                esc = false;
            } else if ch == '\\' {
                esc = true;
            } else if ch == '"' {
                break;
            } else {
                out.push(ch);
            }
        }
        return alloc_cstr(&out);
    }
    alloc_cstr("")
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_get_int(json: *const c_char, key: *const c_char) -> i64 {
    let j = cstr_to_str(json);
    let k = cstr_to_str(key);
    let Some(val) = find_json_value_slice(j, k) else {
        return 0;
    };
    let num: String = val
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '-')
        .collect();
    num.parse::<i64>().unwrap_or(0)
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_get_bool(json: *const c_char, key: *const c_char) -> bool {
    let j = cstr_to_str(json);
    let k = cstr_to_str(key);
    find_json_value_slice(j, k).is_some_and(|v| v.starts_with("true"))
}

#[no_mangle]
pub extern "C" fn aero_json_obj_new() -> i64 {
    let id = fresh_id();
    json_objs().lock().unwrap().insert(id, Vec::new());
    id
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_obj_set_str(id: i64, k: *const c_char, v: *const c_char) {
    if let Some(obj) = json_objs().lock().unwrap().get_mut(&id) {
        let key = cstr_to_str(k).to_string();
        let val = JsonVal::Str(cstr_to_str(v).to_string());
        if let Some(existing) = obj.iter_mut().find(|(ek, _)| ek == &key) {
            existing.1 = val;
        } else {
            obj.push((key, val));
        }
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_json_obj_set_int(id: i64, k: *const c_char, v: i64) {
    if let Some(obj) = json_objs().lock().unwrap().get_mut(&id) {
        let key = cstr_to_str(k).to_string();
        let val = JsonVal::Int(v);
        if let Some(existing) = obj.iter_mut().find(|(ek, _)| ek == &key) {
            existing.1 = val;
        } else {
            obj.push((key, val));
        }
    }
}

#[no_mangle]
pub extern "C" fn aero_json_obj_to_str(id: i64) -> *mut c_char {
    let guard = json_objs().lock().unwrap();
    let Some(entries) = guard.get(&id) else {
        return alloc_cstr("{}");
    };
    let mut out = String::from("{");
    for (idx, (k, v)) in entries.iter().enumerate() {
        if idx > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&k.replace('\\', "\\\\").replace('"', "\\\""));
        out.push_str("\":");
        match v {
            JsonVal::Str(s) => {
                out.push('"');
                out.push_str(
                    &s.replace('\\', "\\\\")
                        .replace('"', "\\\"")
                        .replace('\n', "\\n"),
                );
                out.push('"');
            }
            JsonVal::Int(n) => out.push_str(&n.to_string()),
        }
    }
    out.push('}');
    alloc_cstr(&out)
}

#[no_mangle]
pub extern "C" fn aero_json_obj_free(id: i64) {
    json_objs().lock().unwrap().remove(&id);
}

// ============================================================================
// 3. EMBEDDED PERSISTENT DATABASE (Key-Value disk store)
// ============================================================================

struct AeroDb {
    path: String,
    data: HashMap<String, String>,
}

static DBS: OnceLock<Mutex<HashMap<i64, AeroDb>>> = OnceLock::new();

fn dbs() -> &'static Mutex<HashMap<i64, AeroDb>> {
    DBS.get_or_init(|| Mutex::new(HashMap::new()))
}

fn escape_db_field(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\t', "\\t").replace('\n', "\\n")
}

fn unescape_db_field(s: &str) -> String {
    let mut out = String::new();
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('t') => out.push('\t'),
                Some('n') => out.push('\n'),
                Some('\\') => out.push('\\'),
                Some(o) => out.push(o),
                None => {}
            }
        } else {
            out.push(c);
        }
    }
    out
}

#[no_mangle]
pub unsafe extern "C" fn aero_db_open(path: *const c_char) -> i64 {
    let p = cstr_to_str(path).to_string();
    let mut data = HashMap::new();
    if let Ok(content) = fs::read_to_string(&p) {
        for line in content.lines() {
            if let Some((k, v)) = line.split_once('\t') {
                data.insert(unescape_db_field(k), unescape_db_field(v));
            }
        }
    }
    let id = fresh_id();
    dbs().lock().unwrap().insert(id, AeroDb { path: p, data });
    id
}

#[no_mangle]
pub unsafe extern "C" fn aero_db_put(id: i64, k: *const c_char, v: *const c_char) -> bool {
    if let Some(db) = dbs().lock().unwrap().get_mut(&id) {
        db.data.insert(cstr_to_str(k).to_string(), cstr_to_str(v).to_string());
        true
    } else {
        false
    }
}

#[no_mangle]
pub unsafe extern "C" fn aero_db_get(id: i64, k: *const c_char) -> *mut c_char {
    let key = cstr_to_str(k);
    let val = dbs()
        .lock()
        .unwrap()
        .get(&id)
        .and_then(|db| db.data.get(key))
        .cloned()
        .unwrap_or_default();
    alloc_cstr(&val)
}

#[no_mangle]
pub unsafe extern "C" fn aero_db_has(id: i64, k: *const c_char) -> bool {
    dbs()
        .lock()
        .unwrap()
        .get(&id)
        .is_some_and(|db| db.data.contains_key(cstr_to_str(k)))
}

#[no_mangle]
pub unsafe extern "C" fn aero_db_delete(id: i64, k: *const c_char) -> bool {
    dbs()
        .lock()
        .unwrap()
        .get_mut(&id)
        .and_then(|db| db.data.remove(cstr_to_str(k)))
        .is_some()
}

#[no_mangle]
pub extern "C" fn aero_db_count(id: i64) -> i64 {
    dbs().lock().unwrap().get(&id).map(|db| db.data.len() as i64).unwrap_or(0)
}

#[no_mangle]
pub extern "C" fn aero_db_save(id: i64) -> bool {
    let guard = dbs().lock().unwrap();
    let Some(db) = guard.get(&id) else {
        return false;
    };
    if let Some(parent) = std::path::Path::new(&db.path).parent() {
        if !parent.as_os_str().is_empty() {
            let _ = fs::create_dir_all(parent);
        }
    }
    let mut buf = String::new();
    for (k, v) in &db.data {
        buf.push_str(&escape_db_field(k));
        buf.push('\t');
        buf.push_str(&escape_db_field(v));
        buf.push('\n');
    }
    fs::write(&db.path, buf).is_ok()
}

#[no_mangle]
pub extern "C" fn aero_db_close(id: i64) {
    aero_db_save(id);
    dbs().lock().unwrap().remove(&id);
}
