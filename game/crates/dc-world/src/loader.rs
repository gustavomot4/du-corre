//! Reads blocks on worker threads, so that the game never waits for a disk.

use std::collections::{HashMap, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::sync::{Arc, Condvar, Mutex, MutexGuard, PoisonError};
use std::thread::JoinHandle;

use crate::block::{Block, BlockId, Collider, Mesh};
use crate::codec::DecodeError;
use crate::lamps::LampMap;
use crate::ring::Detail;

/// Triangles in one piece to hit and in one to draw. The engine takes a piece
/// at a time on the main thread, so each must cost well under a frame.
pub const COLLIDER_TRIANGLES: usize = 900;
pub const MESH_TRIANGLES: usize = 3_000;

#[derive(Debug)]
pub enum LoadError {
    Io(PathBuf, std::io::Error),
    Decode(PathBuf, DecodeError),
}

impl core::fmt::Display for LoadError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Io(path, why) => write!(f, "{}: {why}", path.display()),
            Self::Decode(path, why) => write!(f, "{}: {why}", path.display()),
        }
    }
}

impl std::error::Error for LoadError {}

/// A block ready to hand to the engine, already cut in pieces.
pub type Loaded = (BlockId, Detail, Result<Block, LoadError>);

#[derive(Default)]
struct Queue {
    wanted: VecDeque<(BlockId, Detail)>,
    closed: bool,
}

struct Shared {
    queue: Mutex<Queue>,
    ready: Condvar,
}

impl Shared {
    /// A worker that panicked leaves the queue itself in a sound state.
    fn lock(&self) -> MutexGuard<'_, Queue> {
        self.queue.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Dropping it waits for the workers, which matters when they live in a
/// library that is about to be unloaded.
pub struct Loader {
    folder: PathBuf,
    shared: Arc<Shared>,
    done: Receiver<Loaded>,
    workers: Vec<JoinHandle<()>>,
}

impl Loader {
    /// `folder` is the one with `blocks/` and `far/`.
    pub fn new(folder: &Path, threads: usize) -> Self {
        let shared = Arc::new(Shared {
            queue: Mutex::default(),
            ready: Condvar::new(),
        });
        let (send, done) = channel();
        let workers = (0..threads.max(1))
            .map(|_| {
                let shared = Arc::clone(&shared);
                let folder = folder.to_owned();
                let send = send.clone();
                std::thread::spawn(move || work(&shared, &folder, &send))
            })
            .collect();
        Self {
            folder: folder.to_owned(),
            shared,
            done,
            workers,
        }
    }

    /// Replaces everything still waiting with this list, most urgent first.
    /// Returns what was given up, so the caller can ask again later.
    pub fn want(
        &self,
        list: impl IntoIterator<Item = (BlockId, Detail)>,
    ) -> Vec<(BlockId, Detail)> {
        let mut queue = self.shared.lock();
        let given_up = queue.wanted.drain(..).collect();
        queue.wanted.extend(list);
        drop(queue);
        self.shared.ready.notify_all();
        given_up
    }

    /// A finished block, if there is one. Never waits.
    pub fn poll(&self) -> Option<Loaded> {
        self.done.try_recv().ok()
    }

    /// Loads one block right here, for a spawn or a teleport.
    pub fn load_now(&self, id: BlockId, detail: Detail) -> Result<Block, LoadError> {
        read(&self.folder, id, detail)
    }
}

impl Drop for Loader {
    fn drop(&mut self) {
        let mut queue = self.shared.lock();
        queue.closed = true;
        queue.wanted.clear();
        drop(queue);
        self.shared.ready.notify_all();
        for worker in self.workers.drain(..) {
            let _ = worker.join();
        }
    }
}

fn work(shared: &Shared, folder: &Path, send: &Sender<Loaded>) {
    loop {
        let mut queue = shared.lock();
        let (id, detail) = loop {
            if queue.closed {
                return;
            }
            if let Some(next) = queue.wanted.pop_front() {
                break next;
            }
            queue = shared
                .ready
                .wait(queue)
                .unwrap_or_else(PoisonError::into_inner);
        };
        drop(queue);
        if send.send((id, detail, read(folder, id, detail))).is_err() {
            return;
        }
    }
}

/// The light of every lamp in these blocks, on one map. It opens the simplified
/// ones, which carry the same lamps in a twentieth of the bytes; one that cannot
/// be read stays dark, and says why when its turn to be loaded comes.
pub fn read_lamps(folder: &Path, blocks: &[BlockId]) -> LampMap {
    let mut map = LampMap::new(blocks);
    for id in blocks {
        if let Ok(block) = open(folder, *id, Detail::Far) {
            map.add(&block);
        }
    }
    map
}

fn open(folder: &Path, id: BlockId, detail: Detail) -> Result<Block, LoadError> {
    let kind = match detail {
        Detail::Full => "blocks",
        Detail::Far => "far",
    };
    let path = folder.join(kind).join(format!("{}.dcb", id.name()));
    let bytes = std::fs::read(&path).map_err(|e| LoadError::Io(path.clone(), e))?;
    Block::decode(&bytes).map_err(|e| LoadError::Decode(path, e))
}

fn read(folder: &Path, id: BlockId, detail: Detail) -> Result<Block, LoadError> {
    let mut block = open(folder, id, detail)?;
    block.colliders = block
        .colliders
        .iter()
        .flat_map(|c| c.split(COLLIDER_TRIANGLES))
        .collect();
    block.meshes = block
        .meshes
        .iter()
        .flat_map(|m| m.split(MESH_TRIANGLES))
        .collect();
    Ok(block)
}

type Triangle = [u32; 3];

impl Collider {
    /// Cuts the triangles into compact pieces of at most `limit`.
    pub fn split(&self, limit: usize) -> Vec<Self> {
        cluster(&self.positions, &self.indices, limit)
            .iter()
            .map(|triangles| {
                let (kept, indices) = renumber(triangles);
                Self {
                    surface: self.surface,
                    positions: pick(&self.positions, &kept),
                    indices,
                }
            })
            .collect()
    }
}

impl Mesh {
    /// Cuts the triangles into compact pieces of at most `limit`.
    pub fn split(&self, limit: usize) -> Vec<Self> {
        cluster(&self.positions, &self.indices, limit)
            .iter()
            .map(|triangles| {
                let (kept, indices) = renumber(triangles);
                Self {
                    surface: self.surface,
                    positions: pick(&self.positions, &kept),
                    normals: pick(&self.normals, &kept),
                    uvs: pick(&self.uvs, &kept),
                    colors: pick(&self.colors, &kept),
                    indices,
                }
            })
            .collect()
    }
}

fn pick<T: Copy>(from: &[T], kept: &[u32]) -> Vec<T> {
    kept.iter().map(|&i| from[i as usize]).collect()
}

/// The vertices these triangles use, and the triangles in terms of them.
fn renumber(triangles: &[Triangle]) -> (Vec<u32>, Vec<u32>) {
    let mut renumbered = HashMap::new();
    let mut kept = Vec::new();
    let indices = triangles
        .as_flattened()
        .iter()
        .map(|&old| {
            *renumbered.entry(old).or_insert_with(|| {
                kept.push(old);
                kept.len() as u32 - 1
            })
        })
        .collect();
    (kept, indices)
}

/// Groups triangles by halving the longer side of the ground plan until each
/// group fits.
fn cluster(positions: &[[f32; 3]], indices: &[u32], limit: usize) -> Vec<Vec<Triangle>> {
    let middle = |t: &Triangle, axis: usize| -> f32 {
        t.iter().map(|&i| positions[i as usize][axis]).sum::<f32>()
    };
    let mut pending = vec![indices.as_chunks::<3>().0.to_vec()];
    let mut groups = Vec::new();
    while let Some(mut triangles) = pending.pop() {
        if triangles.len() <= limit.max(1) {
            if !triangles.is_empty() {
                groups.push(triangles);
            }
            continue;
        }
        let span = |axis: usize| {
            let (low, high) = triangles
                .iter()
                .map(|t| middle(t, axis))
                .fold((f32::MAX, f32::MIN), |(low, high), m| {
                    (low.min(m), high.max(m))
                });
            high - low
        };
        let axis = if span(0) >= span(2) { 0 } else { 2 };
        let half = triangles.len() / 2;
        triangles.select_nth_unstable_by(half, |a, b| middle(a, axis).total_cmp(&middle(b, axis)));
        pending.push(triangles.split_off(half));
        pending.push(triangles);
    }
    groups
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;
    use crate::block::{Prop, PropKind, Surface};

    #[test]
    fn the_lamps_of_every_block_are_on_one_map() {
        let folder = std::env::temp_dir().join(format!("dc-lamps-{}", std::process::id()));
        let far = folder.join("far");
        assert!(std::fs::create_dir_all(&far).is_ok());
        let ids = [
            BlockId { x: 0, z: 0 },
            BlockId { x: 1, z: 0 },
            BlockId { x: 2, z: 0 },
        ];
        // The last one has no file.
        for id in &ids[..2] {
            let block = Block {
                id: *id,
                meshes: Vec::new(),
                colliders: Vec::new(),
                props: vec![Prop {
                    kind: PropKind::StreetLight,
                    position: [100.0, 0.0, 100.0],
                    yaw: 0.0,
                    scale: 1.0,
                    labels: crate::block::BLANK,
                    phase: None,
                }],
            };
            let path = far.join(format!("{}.dcb", id.name()));
            assert!(std::fs::write(path, block.encode()).is_ok());
        }
        let map = read_lamps(&folder, &ids);
        assert!(std::fs::remove_dir_all(&folder).is_ok());
        let lit = |x: usize| {
            let at = (98 * map.width + x) * 2;
            map.pixels[at] > 0 || map.pixels[at + 1] > 0
        };
        assert_eq!([100, 356, 612].map(lit), [true, true, false]);
    }

    /// A flat square of `side` × `side` cells of 1 m.
    fn floor(side: u32) -> Collider {
        let across = side + 1;
        let positions = (0..across * across)
            .map(|i| [(i % across) as f32, 0.0, (i / across) as f32])
            .collect();
        let indices = (0..side * side)
            .flat_map(|i| {
                let a = i / side * across + i % side;
                [a, a + 1, a + across, a + 1, a + across + 1, a + across]
            })
            .collect();
        Collider {
            surface: Surface::Asphalt,
            positions,
            indices,
        }
    }

    fn area(collider: &Collider) -> f32 {
        let at = |i: u32| collider.positions[i as usize];
        collider
            .indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&[a, b, c]| {
                let (a, b, c) = (at(a), at(b), at(c));
                0.5 * ((b[0] - a[0]) * (c[2] - a[2]) - (b[2] - a[2]) * (c[0] - a[0])).abs()
            })
            .sum()
    }

    #[test]
    fn splitting_keeps_every_triangle_and_the_limit() {
        let whole = floor(40);
        let pieces = whole.split(300);
        assert!(pieces.iter().all(|p| p.indices.len() / 3 <= 300));
        let count: usize = pieces.iter().map(|p| p.indices.len()).sum();
        assert_eq!(count, whole.indices.len());
        let total: f32 = pieces.iter().map(area).sum();
        assert!((total - area(&whole)).abs() < 0.01);
    }

    #[test]
    fn a_split_mesh_keeps_each_vertex_with_its_own_data() {
        let floor = floor(20);
        let n = floor.positions.len();
        let mesh = Mesh {
            surface: Surface::Facade,
            normals: vec![[0.0, 1.0, 0.0]; n],
            uvs: floor.positions.iter().map(|p| [p[0], p[2]]).collect(),
            colors: floor.positions.iter().map(|p| [p[0] as u8; 4]).collect(),
            positions: floor.positions,
            indices: floor.indices,
        };
        let pieces = mesh.split(100);
        assert!(pieces.len() >= 8);
        for piece in &pieces {
            for ((p, uv), color) in piece.positions.iter().zip(&piece.uvs).zip(&piece.colors) {
                assert_eq!([p[0], p[2]], *uv);
                assert_eq!([p[0] as u8; 4], *color);
            }
        }
    }

    #[test]
    fn blocks_arrive_from_the_workers_and_missing_files_are_reported() {
        let folder = std::env::temp_dir().join(format!("dc-world-{}", std::process::id()));
        let id = BlockId { x: 2, z: -1 };
        let block = Block {
            id,
            meshes: Vec::new(),
            colliders: vec![floor(40)],
            props: Vec::new(),
        };
        let written = std::fs::create_dir_all(folder.join("blocks"))
            .and_then(|()| std::fs::write(folder.join("blocks/2_-1.dcb"), block.encode()));
        assert!(written.is_ok(), "{written:?}");

        let loader = Loader::new(&folder, 2);
        loader.want([(id, Detail::Full), (id, Detail::Far)]);
        let start = Instant::now();
        let (mut found, mut missing) = (None, 0);
        while (found.is_none() || missing == 0) && start.elapsed() < Duration::from_secs(20) {
            match loader.poll() {
                Some((_, _, Ok(block))) => found = Some(block),
                Some((_, detail, Err(LoadError::Io(..)))) => {
                    assert_eq!(detail, Detail::Far);
                    missing += 1;
                }
                Some((.., Err(other))) => panic!("{other}"),
                None => std::thread::yield_now(),
            }
        }
        drop(loader);
        let _ = std::fs::remove_dir_all(&folder);
        let pieces = found.map(|b| b.colliders.len()).unwrap_or_default();
        assert_eq!(pieces, 4);
        assert_eq!(missing, 1);
    }

    #[test]
    fn a_new_list_replaces_what_was_waiting() {
        let loader = Loader::new(Path::new("nowhere"), 1);
        let many: Vec<_> = (0..200)
            .map(|x| (BlockId { x, z: 0 }, Detail::Far))
            .collect();
        loader.want(many.iter().copied());
        // The worker may or may not have taken some already; what comes back is
        // the tail it had not reached, still in order.
        let left = loader.want([]);
        assert!(many.ends_with(&left));
        assert!(loader.want([]).is_empty());
    }
}
