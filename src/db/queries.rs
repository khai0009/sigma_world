// src/db/queries.rs
pub fn load_materials(conn: &Connection) -> Vec<TopoMaterial> {
    conn.prepare("SELECT * FROM topo_material")
        .unwrap()
        .query_map([], |row| {
            Ok(TopoMaterial {
                id: row.get(0)?,
                name: row.get(1)?,
                q1_omega: row.get(2)?,
                 q2_kappa: row.get(3)?,
            
  q3_tension: row.get(4)?,
  q4_consciousness: row.get(5)?,
  q5_structure: row.get(6)?,
  q6_size: row.get(7)?,
  q7_fatigue : row.get(8)?,
  z0_impedance: row.get(9)?,
  lambda_coupling: row.get(10)?,
  max_tension: row.get(11)?,
  base_color_r: row.get(12)?,
  base_color_g : row.get(13)?,
  base_color_b : row.get(14)?,
  scattering: row.get(15)?,       
  glow_threshold: row.get(16)?,
                
            })
        })
        .unwrap()
        .collect()
}