//! Shared binary format and set oracle for the CodeQL predicate exports.
use std::collections::HashMap;
use std::path::Path;

pub type Result<T, E = Box<dyn std::error::Error + Send + Sync>> = std::result::Result<T, E>;

/// `relations.tsv` of an encoded directory.
pub struct Manifest(HashMap<String, (usize, usize)>);

impl Manifest {
    pub fn read(dir: &Path) -> Result<Self> {
        let text = std::fs::read_to_string(dir.join("relations.tsv"))?;
        let mut map = HashMap::new();
        for line in text.lines().filter(|l| !l.is_empty()) {
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() != 3 {
                return Err(format!("relations.tsv: bad line {line:?}").into());
            }
            let arity = cols[1].parse()?;
            if arity == 0
                || map
                    .insert(cols[0].to_owned(), (arity, cols[2].parse()?))
                    .is_some()
            {
                return Err(
                    format!("relations.tsv: duplicate or zero-arity relation {line:?}").into(),
                );
            }
        }
        Ok(Self(map))
    }

    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.0.keys().map(String::as_str)
    }

    /// Flat code rows of one relation (row-major).
    pub fn flat(&self, dir: &Path, name: &str) -> Result<(usize, Vec<u32>)> {
        let &(arity, rows) = self
            .0
            .get(name)
            .ok_or_else(|| format!("relations.tsv: no {name}"))?;
        let bytes = std::fs::read(dir.join(format!("{name}.u32")))?;
        if bytes.len() != arity * rows * 4 {
            return Err(format!(
                "{name}.u32: {} bytes, expected {}",
                bytes.len(),
                arity * rows * 4
            )
            .into());
        }
        let flat = bytes
            .chunks_exact(4)
            .map(|b| u32::from_le_bytes([b[0], b[1], b[2], b[3]]))
            .collect();
        Ok((arity, flat))
    }

    pub fn rows<const N: usize>(&self, dir: &Path, name: &str) -> Result<Vec<[u32; N]>> {
        let (arity, flat) = self.flat(dir, name)?;
        if arity != N {
            return Err(format!("{name}: arity {arity}, expected {N}").into());
        }
        Ok(flat
            .chunks_exact(N)
            .map(|c| std::array::from_fn(|i| c[i]))
            .collect())
    }
}

/// Every exported output: (CodeQL export name, arity, flat rows in export column order).
pub struct Results {
    pub relations: Vec<(&'static str, usize, Vec<u32>)>,
}

/// Outputs written by [`dump`], as (name, arity, flat rows).
pub fn load_dump(dir: &Path) -> Result<Vec<(String, usize, Vec<u32>)>> {
    let manifest = Manifest::read(dir)?;
    let mut names: Vec<String> = manifest.names().map(str::to_owned).collect();
    names.sort();
    names
        .into_iter()
        .map(|name| {
            let (arity, flat) = manifest.flat(dir, &name)?;
            Ok((name, arity, flat))
        })
        .collect()
}

/// Write every output as `<name>.u32` plus `relations.tsv` (the encoded-directory layout).
pub fn dump<N: AsRef<str>>(relations: &[(N, usize, Vec<u32>)], dir: &Path) -> Result<()> {
    use std::io::Write;
    std::fs::create_dir_all(dir)?;
    let mut manifest = String::new();
    for (name, arity, flat) in relations {
        let name = name.as_ref();
        let mut out = std::io::BufWriter::with_capacity(
            1 << 22,
            std::fs::File::create(dir.join(format!("{name}.u32")))?,
        );
        for v in flat {
            out.write_all(&v.to_le_bytes())?;
        }
        out.flush()?;
        manifest.push_str(&format!(
            "{name}\t{arity}\t{}\n",
            flat.len() / arity.max(&1)
        ));
    }
    std::fs::write(dir.join("relations.tsv"), manifest)?;
    Ok(())
}

/// One `compare` line per relation and the `exact k/n` summary.
pub fn print_comparisons(comparisons: &[Comparison]) -> Result<()> {
    let mut exact = 0;
    for c in comparisons {
        exact += usize::from(c.exact());
        println!(
            "compare\t{}\t{}\t{}\t{:016x}\t{:016x}\tmissing={}\textra={}\t{}",
            c.name,
            c.ours,
            c.codeql,
            c.ours_digest,
            c.codeql_digest,
            c.missing,
            c.extra,
            if c.exact() { "EXACT" } else { "DIFF" }
        );
    }
    println!("exact\t{exact}/{}", comparisons.len());
    if exact != comparisons.len() || exact == 0 {
        return Err("output mismatch".into());
    }
    Ok(())
}

/// Row indices of `flat` in sorted order with duplicate rows removed, and an order-independent
/// digest (FNV-1a 64 over the sorted distinct rows). Rows stay in `flat`; only a u32 index per row
/// is allocated, so vscode-scale relations (10^8 rows) compare in place.
pub fn canonical(arity: usize, flat: &[u32]) -> (Vec<u32>, u64) {
    let arity = arity.max(1);
    let row = |i: u32| &flat[i as usize * arity..(i as usize + 1) * arity];
    let mut idx: Vec<u32> = (0..u32::try_from(flat.len() / arity).expect("rows fit u32")).collect();
    idx.sort_unstable_by(|&a, &b| row(a).cmp(row(b)));
    idx.dedup_by(|a, b| row(*a) == row(*b));
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for &i in &idx {
        for v in row(i) {
            for b in v.to_le_bytes() {
                h ^= u64::from(b);
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    (idx, h)
}

/// One output relation compared with CodeQL's tuples.
pub struct Comparison {
    pub name: String,
    pub ours: usize,
    pub codeql: usize,
    pub ours_digest: u64,
    pub codeql_digest: u64,
    pub missing: usize,
    pub extra: usize,
}

impl Comparison {
    pub fn exact(&self) -> bool {
        self.missing == 0 && self.extra == 0 && self.ours_digest == self.codeql_digest
    }
}

/// Compare every output with CodeQL's encoded `out_*` relation of `dir`.
pub fn compare<N: AsRef<str>>(
    relations: &[(N, usize, Vec<u32>)],
    dir: &Path,
) -> Result<Vec<Comparison>> {
    let manifest = Manifest::read(dir)?;
    let expected: std::collections::BTreeSet<_> =
        manifest.names().filter(|n| n.starts_with("out_")).collect();
    let actual: std::collections::BTreeSet<_> =
        relations.iter().map(|(name, _, _)| name.as_ref()).collect();
    if expected != actual || actual.len() != relations.len() {
        return Err("output names do not match the reference manifest".into());
    }
    let mut out = Vec::with_capacity(relations.len());
    for (name, arity, flat) in relations {
        let name = name.as_ref();
        let (expected_arity, expected) = manifest.flat(dir, name)?;
        if expected_arity != *arity {
            return Err(format!("{name}: arity {arity} vs CodeQL {expected_arity}").into());
        }
        let (ours, ours_digest) = canonical(*arity, flat);
        let (theirs, codeql_digest) = canonical(*arity, &expected);
        // Merge the two sorted distinct row lists.
        let a = (*arity).max(1);
        let (mut i, mut j, mut missing, mut extra) = (0, 0, 0, 0);
        while i < ours.len() || j < theirs.len() {
            let o = ours
                .get(i)
                .map(|&r| &flat[r as usize * a..(r as usize + 1) * a]);
            let t = theirs
                .get(j)
                .map(|&r| &expected[r as usize * a..(r as usize + 1) * a]);
            match (o, t) {
                (Some(o), Some(t)) if o == t => (i, j) = (i + 1, j + 1),
                (Some(o), Some(t)) if o < t => (i, extra) = (i + 1, extra + 1),
                (Some(_), None) => (i, extra) = (i + 1, extra + 1),
                _ => (j, missing) = (j + 1, missing + 1),
            }
        }
        out.push(Comparison {
            name: name.to_owned(),
            ours: ours.len(),
            codeql: theirs.len(),
            ours_digest,
            codeql_digest,
            missing,
            extra,
        });
    }
    Ok(out)
}
