// src/db/connection.rs
use rusqlite::Connection;
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::Duration;

pub struct AsyncDbWriter {
    conn: Arc<Mutex<Connection>>,
    pending_writes: Arc<Mutex<Vec<DbEvent>>>,
}

impl AsyncDbWriter {
    pub fn new(path: &str) -> Self {
        let conn = Connection::open(path).unwrap();
        
        // ═══ ENABLE WAL MODE ═══
        conn.execute("PRAGMA journal_mode=WAL", []).unwrap();
        conn.execute("PRAGMA synchronous=NORMAL", []).unwrap();
        
        let writer = AsyncDbWriter {
            conn: Arc::new(Mutex::new(conn)),
            pending_writes: Arc::new(Mutex::new(Vec::new())),
        };
        
        // ═══ BACKGROUND WRITER THREAD ═══
        let conn_clone = writer.conn.clone();
        let pending_clone = writer.pending_writes.clone();
        
        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(5));  // Ghi mỗi 5 giây
                
                let events = {
                    let mut pending = pending_clone.lock().unwrap();
                    std::mem::take(&mut *pending)  // Lấy hết events
                };
                
                if !events.is_empty() {
                    let conn = conn_clone.lock().unwrap();
                    let tx = conn.unchecked_transaction().unwrap();
                    
                    for event in events {
                        match event {
                            DbEvent::SaveMemory { person_id, content, importance } => {
                                tx.execute(
                                    "INSERT INTO ai_memory (person_id, memory_type, content, importance) VALUES (?1, 'event', ?2, ?3)",
                                    params![person_id, content, importance],
                                ).ok();
                            }
                            DbEvent::UpdatePerson { person_id, location_id } => {
                                tx.execute(
                                    "UPDATE person SET current_location_id = ?1 WHERE person_id = ?2",
                                    params![location_id, person_id],
                                ).ok();
                            }
                        }
                    }
                    
                    tx.commit().unwrap();
                }
            }
        });
        
        writer
    }
    
    pub fn queue_write(&self, event: DbEvent) {
        self.pending_writes.lock().unwrap().push(event);
    }
}

#[derive(Clone, Debug)]
pub enum DbEvent {
    SaveMemory { person_id: i64, content: String, importance: i32 },
    UpdatePerson { person_id: i64, location_id: i64 },
}