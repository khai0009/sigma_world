pub mod spatial_hash {
    use super::math::Vec2;
    use std::collections::HashMap;
    
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    struct GridCell {
        x: i32,
        y: i32,
    }
    
    pub struct SpatialHash {
        cell_size: f64,
        grid: HashMap<GridCell, Vec<u64>>,
    }
    
    impl SpatialHash {
        pub fn new(cell_size: f64) -> Self {
            Self {
                cell_size,
                grid: HashMap::new(),
            }
        }
        
        pub fn clear(&mut self) {
            self.grid.clear();
        }
        
        fn to_cell(&self, pos: Vec2) -> GridCell {
            GridCell {
                x: (pos.x / self.cell_size).floor() as i32,
                y: (pos.y / self.cell_size).floor() as i32,
            }
        }
        
        fn get_occupied_cells(&self, pos: Vec2, radius: f64) -> Vec<GridCell> {
            let cells_radius = (radius / self.cell_size).ceil() as i32;
            let center = self.to_cell(pos);
            
            let mut cells = Vec::new();
            for dx in -cells_radius..=cells_radius {
                for dy in -cells_radius..=cells_radius {
                    cells.push(GridCell {
                        x: center.x + dx,
                        y: center.y + dy,
                    });
                }
            }
            cells
        }
        
        pub fn insert(&mut self, id: u64, pos: Vec2, radius: f64) {
            let cells = self.get_occupied_cells(pos, radius);
            for cell in cells {
                self.grid.entry(cell).or_default().push(id);
            }
        }
        
        pub fn query_radius(&self, pos: Vec2, radius: f64) -> Vec<u64> {
            let cells = self.get_occupied_cells(pos, radius);
            let mut result = Vec::new();
            
            for cell in cells {
                if let Some(ids) = self.grid.get(&cell) {
                    result.extend_from_slice(ids);
                }
            }
            
            // Remove duplicates
            result.sort_unstable();
            result.dedup();
            result
        }
        
        pub fn find_potential_collisions(&self) -> Vec<(u64, u64)> {
            let mut pairs = Vec::new();
            
            for cell_bodies in self.grid.values() {
                for i in 0..cell_bodies.len() {
                    for j in (i + 1)..cell_bodies.len() {
                        pairs.push((cell_bodies[i], cell_bodies[j]));
                    }
                }
            }
            
            pairs
        }
    }
}