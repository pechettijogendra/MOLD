//! Performance benchmarks for mold-core.
//!
//! Run with: cargo bench --package mold-core

use criterion::{black_box, criterion_group, criterion_main, Criterion};
use mold_core::{Address, Edit, Element, ElementKind, Recipe, Tissue, Value};
use std::collections::HashMap;

fn build_tissue(num_elements: usize) -> Tissue {
    let mut tissue = Tissue::new();
    for i in 0..num_elements {
        let addr = Address::root("bench").child(format!("elem-{}", i));
        let el = Element {
            address: addr.clone(),
            kind: ElementKind::Panel,
            label: Some(format!("Element {}", i)),
            properties: HashMap::from([
                ("fill".into(), Value::Color([0, 128, 255, 255])),
                ("opacity".into(), Value::Num(1.0)),
                ("editable".into(), Value::Bool(true)),
            ]),
            children: Vec::new(),
            editable: true,
        };
        tissue.insert(el);
    }
    tissue.roots = vec![Address::root("bench")];
    tissue
}

fn bench_tissue_insert(c: &mut Criterion) {
    c.bench_function("tissue_insert_1000", |b| {
        b.iter(|| {
            let mut tissue = Tissue::new();
            for i in 0..1000usize {
                let addr = Address::root("bench").child(format!("elem-{}", i));
                let el = Element {
                    address: addr.clone(),
                    kind: ElementKind::Panel,
                    label: None,
                    properties: HashMap::new(),
                    children: Vec::new(),
                    editable: true,
                };
                tissue.insert(el);
            }
            black_box(tissue)
        })
    });
}

fn bench_tissue_topo_order(c: &mut Criterion) {
    let tissue = build_tissue(1000);
    c.bench_function("tissue_topo_order_1000", |b| {
        b.iter(|| {
            let _ = black_box(tissue.topo_order());
        })
    });
}

fn bench_tissue_diff(c: &mut Criterion) {
    let left = build_tissue(500);
    let mut right = build_tissue(500);
    // Make a change in right
    if let Some(el) = right.nodes.get_mut(&Address::root("bench").child("elem-100")) {
        el.properties.insert("fill".into(), Value::Color([255, 0, 0, 255]));
    }
    c.bench_function("tissue_diff_500", |b| {
        b.iter(|| {
            let _ = black_box(mold_core::diff(&left, &right));
        })
    });
}

fn bench_recipe_apply(c: &mut Criterion) {
    let tissue = build_tissue(100);
    let mut recipe = Recipe::new("bench", "set colors", "bench");
    for i in 0..50usize {
        let addr = Address::root("bench").child(format!("elem-{}", i));
        recipe.push(Edit::Set {
            addr,
            key: "fill".into(),
            value: Value::Color([255, 0, 0, 255]),
        });
    }
    c.bench_function("recipe_apply_50_edits", |b| {
        b.iter(|| {
            let mut t = tissue.clone();
            let _ = black_box(recipe.apply(&mut t));
        })
    });
}

fn bench_recipe_serialize(c: &mut Criterion) {
    let mut recipe = Recipe::new("bench", "serialize test", "bench");
    for i in 0..100usize {
        let addr = Address::root("bench").child(format!("elem-{}", i));
        recipe.push(Edit::Set {
            addr,
            key: "prop".into(),
            value: Value::Num(i as f64),
        });
    }
    c.bench_function("recipe_serialize_100_edits", |b| {
        b.iter(|| {
            let json = serde_json::to_string(&recipe).unwrap();
            black_box(json.len())
        })
    });
}

fn bench_address_resolution(c: &mut Criterion) {
    let tissue = build_tissue(1000);
    let addr = Address::root("bench").child("elem-500");
    c.bench_function("address_lookup_1000", |b| {
        b.iter(|| {
            let _ = black_box(tissue.get(&addr));
        })
    });
}

criterion_group!(
    benches,
    bench_tissue_insert,
    bench_tissue_topo_order,
    bench_tissue_diff,
    bench_recipe_apply,
    bench_recipe_serialize,
    bench_address_resolution,
);
criterion_main!(benches);
