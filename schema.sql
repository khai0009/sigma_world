-- SQLite-compatible schema for simulation database
-- Includes all original tables + topo_material with sample data

CREATE TABLE country (
  country_id INTEGER PRIMARY KEY,
  code TEXT UNIQUE NOT NULL,
  name TEXT NOT NULL,
  currency_code TEXT NOT NULL
);

CREATE TABLE region (
  region_id INTEGER PRIMARY KEY,
  country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  name TEXT NOT NULL,
  timezone TEXT NOT NULL
);

CREATE TABLE location (
  location_id INTEGER PRIMARY KEY,
  region_id INTEGER NOT NULL REFERENCES region(region_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  name TEXT NOT NULL,
  coord_x REAL NOT NULL,
  coord_y REAL NOT NULL,
  type TEXT NOT NULL,
  bounding_radius_m REAL NOT NULL DEFAULT 0.0
);

CREATE TABLE industry (
  industry_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL
);

CREATE TABLE job (
  job_id INTEGER PRIMARY KEY,
  industry_id INTEGER NOT NULL REFERENCES industry(industry_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  name TEXT NOT NULL,
  min_strength INTEGER NOT NULL CHECK (min_strength >= 0),
  salary_min REAL NOT NULL CHECK (salary_min >= 0),
  salary_max REAL NOT NULL CHECK (salary_max >= salary_min)
);

CREATE TABLE skill (
  skill_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  category TEXT NOT NULL
);

CREATE TABLE certificate (
  certificate_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  issuing_org TEXT NOT NULL
);

CREATE TABLE item_type (
  item_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  weight REAL NOT NULL CHECK (weight >= 0),
  value REAL NOT NULL CHECK (value >= 0),
  consumable INTEGER NOT NULL DEFAULT 0,
  grip_point_offset_x REAL NOT NULL DEFAULT 0.0,
  grip_point_offset_y REAL NOT NULL DEFAULT 0.0
);

CREATE TABLE asset_type (
  asset_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  depreciable INTEGER NOT NULL DEFAULT 1,
  lift_point_offset_x REAL NOT NULL DEFAULT 0.0,
  lift_point_offset_y REAL NOT NULL DEFAULT 0.0
);

CREATE TABLE person (
  person_id INTEGER PRIMARY KEY,
  name TEXT NOT NULL,
  birth_date TEXT,
  hometown_country_id INTEGER REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE SET NULL,
  current_country_id INTEGER REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE SET NULL,
  current_region_id INTEGER REFERENCES region(region_id) ON UPDATE CASCADE ON DELETE SET NULL,
  current_location_id INTEGER REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE SET NULL
);

CREATE TABLE person_tag (
  tag_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  tag_type TEXT NOT NULL,
  value TEXT NOT NULL
);

CREATE TABLE person_skill (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  skill_id INTEGER NOT NULL REFERENCES skill(skill_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  level INTEGER NOT NULL CHECK (level BETWEEN 1 AND 10),
  years_experience REAL NOT NULL CHECK (years_experience >= 0),
  PRIMARY KEY (person_id, skill_id)
);

CREATE TABLE person_certificate (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  certificate_id INTEGER NOT NULL REFERENCES certificate(certificate_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  obtained_date TEXT NOT NULL,
  expiry_date TEXT,
  PRIMARY KEY (person_id, certificate_id)
);

CREATE TABLE job_skill (
  job_id INTEGER NOT NULL REFERENCES job(job_id) ON UPDATE CASCADE ON DELETE CASCADE,
  skill_id INTEGER NOT NULL REFERENCES skill(skill_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  required_level INTEGER NOT NULL CHECK (required_level BETWEEN 1 AND 10),
  PRIMARY KEY (job_id, skill_id)
);

CREATE TABLE person_relationship (
  person_id_a INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  person_id_b INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  relation_type TEXT NOT NULL,
  intimacy INTEGER NOT NULL CHECK (intimacy BETWEEN -100 AND 100),
  since_date TEXT NOT NULL,
  PRIMARY KEY (person_id_a, person_id_b, relation_type)
);

CREATE TABLE asset (
  asset_id INTEGER PRIMARY KEY,
  asset_type_id INTEGER NOT NULL REFERENCES asset_type(asset_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  current_value REAL NOT NULL CHECK (current_value >= 0),
  purchase_value REAL NOT NULL CHECK (purchase_value >= 0)
);

CREATE TABLE person_asset (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  asset_id INTEGER NOT NULL REFERENCES asset(asset_id) ON UPDATE CASCADE ON DELETE CASCADE,
  acquired_date TEXT NOT NULL,
  asset_type_id INTEGER REFERENCES asset_type(asset_type_id) ON UPDATE CASCADE ON DELETE SET NULL,
  PRIMARY KEY (person_id, asset_id)
);

CREATE TABLE inventory (
  inventory_id INTEGER PRIMARY KEY,
  owner_type TEXT NOT NULL,
  owner_id INTEGER NOT NULL
);

CREATE TABLE inventory_item (
  inv_item_id INTEGER PRIMARY KEY,
  inventory_id INTEGER NOT NULL REFERENCES inventory(inventory_id) ON UPDATE CASCADE ON DELETE CASCADE,
  item_type_id INTEGER NOT NULL REFERENCES item_type(item_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  quantity INTEGER NOT NULL CHECK (quantity >= 0),
  acquired_date TEXT
);

CREATE TABLE housing_unit (
  housing_id INTEGER PRIMARY KEY,
  location_id INTEGER NOT NULL REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  owner_person_id INTEGER REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE SET NULL,
  rent_price REAL CHECK (rent_price >= 0),
  size_m2 REAL CHECK (size_m2 >= 0)
);

CREATE TABLE residency (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  housing_id INTEGER NOT NULL REFERENCES housing_unit(housing_id) ON UPDATE CASCADE ON DELETE CASCADE,
  move_in_date TEXT NOT NULL,
  move_out_date TEXT,
  PRIMARY KEY (person_id, housing_id)
);

CREATE TABLE stat_type (
  stat_type_id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE
);

CREATE TABLE entity_stat (
  owner_type TEXT NOT NULL,
  owner_id INTEGER NOT NULL,
  stat_type_id INTEGER NOT NULL REFERENCES stat_type(stat_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  value REAL NOT NULL,
  last_update TEXT NOT NULL DEFAULT (datetime('now')),
  PRIMARY KEY (owner_type, owner_id, stat_type_id)
);

CREATE TABLE need_type (
  need_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  decay_rate_per_hour REAL NOT NULL CHECK (decay_rate_per_hour >= 0)
);

CREATE TABLE person_need (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  need_type_id INTEGER NOT NULL REFERENCES need_type(need_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  urgency INTEGER NOT NULL CHECK (urgency BETWEEN 0 AND 100),
  PRIMARY KEY (person_id, need_type_id)
);

CREATE TABLE mobility_constraint (
  constraint_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  locomotion_modifier REAL NOT NULL,
  strength_modifier REAL NOT NULL
);

CREATE TABLE person_health_record (
  record_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  mobility_constraint_id INTEGER REFERENCES mobility_constraint(constraint_id) ON UPDATE CASCADE ON DELETE SET NULL,
  disease_or_injury TEXT NOT NULL,
  diagnosed_date TEXT NOT NULL,
  cured_date TEXT
);

CREATE TABLE currency_type (
  currency_code TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  symbol TEXT NOT NULL
);

CREATE TABLE account (
  account_id INTEGER PRIMARY KEY,
  owner_type TEXT NOT NULL,
  owner_id INTEGER NOT NULL,
  currency_code TEXT NOT NULL REFERENCES currency_type(currency_code) ON UPDATE CASCADE ON DELETE RESTRICT,
  balance REAL NOT NULL DEFAULT 0
);

CREATE TABLE transaction_ledger (
  tx_id INTEGER PRIMARY KEY,
  debit_account_id INTEGER NOT NULL REFERENCES account(account_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  credit_account_id INTEGER NOT NULL REFERENCES account(account_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  amount REAL NOT NULL CHECK (amount > 0),
  currency TEXT NOT NULL REFERENCES currency_type(currency_code) ON UPDATE CASCADE ON DELETE RESTRICT,
  tx_date TEXT NOT NULL DEFAULT (datetime('now')),
  event_id INTEGER,
  description TEXT
);

CREATE TABLE income_expense_category (
  category_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL
);

CREATE TABLE income_expense_log (
  log_id INTEGER PRIMARY KEY,
  account_id INTEGER NOT NULL REFERENCES account(account_id) ON UPDATE CASCADE ON DELETE CASCADE,
  category_id INTEGER NOT NULL REFERENCES income_expense_category(category_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  amount REAL NOT NULL,
  log_date TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE workplace (
  workplace_id INTEGER PRIMARY KEY,
  location_id INTEGER NOT NULL REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  industry_id INTEGER NOT NULL REFERENCES industry(industry_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  name TEXT NOT NULL
);

CREATE TABLE department (
  dept_id INTEGER PRIMARY KEY,
  workplace_id INTEGER NOT NULL REFERENCES workplace(workplace_id) ON UPDATE CASCADE ON DELETE CASCADE,
  name TEXT NOT NULL
);

CREATE TABLE workplace_role (
  role_id INTEGER PRIMARY KEY,
  dept_id INTEGER NOT NULL REFERENCES department(dept_id) ON UPDATE CASCADE ON DELETE CASCADE,
  job_id INTEGER NOT NULL REFERENCES job(job_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  salary_range TEXT
);

CREATE TABLE workplace_employee (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  role_id INTEGER NOT NULL REFERENCES workplace_role(role_id) ON UPDATE CASCADE ON DELETE CASCADE,
  start_date TEXT NOT NULL,
  end_date TEXT,
  salary_current REAL,
  PRIMARY KEY (person_id, role_id)
);

CREATE TABLE workplace_schedule (
  schedule_id INTEGER PRIMARY KEY,
  workplace_id INTEGER NOT NULL REFERENCES workplace(workplace_id) ON UPDATE CASCADE ON DELETE CASCADE,
  day_of_week INTEGER NOT NULL CHECK (day_of_week BETWEEN 0 AND 6),
  start_time TEXT NOT NULL,
  end_time TEXT NOT NULL
);

CREATE TABLE workplace_rule (
  rule_id INTEGER PRIMARY KEY,
  workplace_id INTEGER NOT NULL REFERENCES workplace(workplace_id) ON UPDATE CASCADE ON DELETE CASCADE,
  description TEXT NOT NULL,
  severity INTEGER NOT NULL CHECK (severity BETWEEN 1 AND 10)
);

CREATE TABLE workplace_inventory (
  inventory_id INTEGER PRIMARY KEY REFERENCES inventory(inventory_id) ON UPDATE CASCADE ON DELETE CASCADE,
  workplace_id INTEGER NOT NULL REFERENCES workplace(workplace_id) ON UPDATE CASCADE ON DELETE CASCADE
);

CREATE TABLE workplace_event (
  workplace_id INTEGER NOT NULL REFERENCES workplace(workplace_id) ON UPDATE CASCADE ON DELETE CASCADE,
  event_id INTEGER NOT NULL,
  PRIMARY KEY (workplace_id, event_id)
);

CREATE TABLE quest_type (
  quest_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  repeatable INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE quest (
  quest_id INTEGER PRIMARY KEY,
  quest_type_id INTEGER NOT NULL REFERENCES quest_type(quest_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  giver_person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  target_person_id INTEGER REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE SET NULL
);

CREATE TABLE person_quest_progress (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  quest_id INTEGER NOT NULL REFERENCES quest(quest_id) ON UPDATE CASCADE ON DELETE CASCADE,
  status TEXT NOT NULL,
  progress REAL NOT NULL DEFAULT 0.0,
  accepted_date TEXT NOT NULL DEFAULT (datetime('now')),
  PRIMARY KEY (person_id, quest_id)
);

CREATE TABLE task_type (
  task_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  duration_hours REAL NOT NULL CHECK (duration_hours >= 0)
);

CREATE TABLE task (
  task_id INTEGER PRIMARY KEY,
  task_type_id INTEGER NOT NULL REFERENCES task_type(task_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  parent_type TEXT NOT NULL,
  parent_id INTEGER NOT NULL,
  assigned_to_person_id INTEGER REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE SET NULL
);

CREATE TABLE task_participant (
  task_id INTEGER NOT NULL REFERENCES task(task_id) ON UPDATE CASCADE ON DELETE CASCADE,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  role TEXT NOT NULL,
  PRIMARY KEY (task_id, person_id)
);

CREATE TABLE event_type (
  event_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  severity_weight REAL NOT NULL CHECK (severity_weight >= 0),
  event_scope TEXT NOT NULL
);

CREATE TABLE event (
  event_id INTEGER PRIMARY KEY,
  event_type_id INTEGER NOT NULL REFERENCES event_type(event_type_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  timestamp TEXT NOT NULL DEFAULT (datetime('now')),
  location_id INTEGER REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE SET NULL,
  description TEXT
);

CREATE TABLE event_participant (
  event_id INTEGER NOT NULL REFERENCES event(event_id) ON UPDATE CASCADE ON DELETE CASCADE,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  role TEXT NOT NULL,
  PRIMARY KEY (event_id, person_id)
);

CREATE TABLE event_retention (
  event_id INTEGER PRIMARY KEY REFERENCES event(event_id) ON UPDATE CASCADE ON DELETE CASCADE,
  severity_calculated REAL NOT NULL CHECK (severity_calculated >= 0),
  retention_policy TEXT NOT NULL
);

CREATE TABLE travel_route (
  route_id INTEGER PRIMARY KEY,
  from_location_id INTEGER NOT NULL REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  to_location_id INTEGER NOT NULL REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  distance_km REAL NOT NULL CHECK (distance_km >= 0),
  duration_hours REAL NOT NULL CHECK (duration_hours >= 0)
);

CREATE TABLE travel_log (
  travel_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  route_id INTEGER NOT NULL REFERENCES travel_route(route_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  departure_time TEXT NOT NULL,
  arrival_time TEXT
);

CREATE TABLE world_event (
  event_id INTEGER PRIMARY KEY REFERENCES event(event_id) ON UPDATE CASCADE ON DELETE CASCADE,
  affects_region_id INTEGER NOT NULL REFERENCES region(region_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  impact_radius_km REAL NOT NULL CHECK (impact_radius_km >= 0)
);

CREATE TABLE animal_species (
  species_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  is_domestic INTEGER NOT NULL DEFAULT 0,
  habitat_type TEXT NOT NULL
);

CREATE TABLE animal (
  animal_id INTEGER PRIMARY KEY,
  species_id INTEGER NOT NULL REFERENCES animal_species(species_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  name TEXT,
  owner_person_id INTEGER REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE SET NULL,
  birth_date TEXT,
  gender TEXT
);

CREATE TABLE animal_health_record (
  record_id INTEGER PRIMARY KEY,
  animal_id INTEGER NOT NULL REFERENCES animal(animal_id) ON UPDATE CASCADE ON DELETE CASCADE,
  condition TEXT NOT NULL,
  recorded_date TEXT NOT NULL
);

CREATE TABLE animal_inventory (
  inventory_id INTEGER PRIMARY KEY,
  animal_id INTEGER NOT NULL REFERENCES animal(animal_id) ON UPDATE CASCADE ON DELETE CASCADE
);

CREATE TABLE wildlife_habitat (
  species_id INTEGER NOT NULL REFERENCES animal_species(species_id) ON UPDATE CASCADE ON DELETE CASCADE,
  location_id INTEGER NOT NULL REFERENCES location(location_id) ON UPDATE CASCADE ON DELETE CASCADE,
  PRIMARY KEY (species_id, location_id)
);

CREATE TABLE ai_memory (
  memory_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  memory_type TEXT NOT NULL,
  content TEXT NOT NULL,
  timestamp TEXT NOT NULL DEFAULT (datetime('now')),
  importance INTEGER NOT NULL CHECK (importance BETWEEN 0 AND 100),
  last_recall TEXT
);

CREATE TABLE ai_blackboard (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  key TEXT NOT NULL,
  value TEXT,
  updated_timestamp TEXT NOT NULL DEFAULT (datetime('now')),
  PRIMARY KEY (person_id, key)
);

CREATE TABLE behavior_tree (
  tree_id INTEGER PRIMARY KEY,
  person_id INTEGER REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE SET NULL,
  name TEXT NOT NULL
);

CREATE TABLE bt_node (
  node_id INTEGER PRIMARY KEY,
  tree_id INTEGER NOT NULL REFERENCES behavior_tree(tree_id) ON UPDATE CASCADE ON DELETE CASCADE,
  parent_node_id INTEGER REFERENCES bt_node(node_id) ON UPDATE CASCADE ON DELETE SET NULL,
  node_type TEXT NOT NULL,
  condition_stat_type_id INTEGER REFERENCES stat_type(stat_type_id) ON UPDATE CASCADE ON DELETE SET NULL,
  condition_value REAL,
  action_type_id INTEGER
);

CREATE TABLE ai_state (
  state_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  current_mood TEXT,
  current_goal TEXT,
  energy_level REAL,
  fear_level REAL,
  active_behavior_tree_id INTEGER REFERENCES behavior_tree(tree_id) ON UPDATE CASCADE ON DELETE SET NULL
);

CREATE TABLE ai_goal (
  goal_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  goal_type TEXT NOT NULL,
  priority INTEGER NOT NULL CHECK (priority BETWEEN 1 AND 100),
  created_date TEXT NOT NULL DEFAULT (datetime('now')),
  completed_date TEXT
);

CREATE TABLE owner_type (
  owner_type_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL
);

CREATE TABLE passport (
  passport_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  issue_date TEXT NOT NULL,
  expiry_date TEXT NOT NULL
);

CREATE TABLE visa (
  visa_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  from_country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  to_country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  valid_from TEXT NOT NULL,
  valid_to TEXT NOT NULL,
  visa_type TEXT NOT NULL
);

CREATE TABLE visa_requirement (
  from_country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE CASCADE,
  to_country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE CASCADE,
  required_visa_type TEXT,
  PRIMARY KEY (from_country_id, to_country_id)
);

CREATE TABLE immigration_status (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  current_country_id INTEGER NOT NULL REFERENCES country(country_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  status TEXT NOT NULL,
  since_date TEXT NOT NULL,
  PRIMARY KEY (person_id, current_country_id)
);

CREATE TABLE personality_trait_type (
  traittype_id INTEGER PRIMARY KEY,
  name TEXT UNIQUE NOT NULL,
  axis TEXT NOT NULL
);

CREATE TABLE personality_trait (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  traittype_id INTEGER NOT NULL REFERENCES personality_trait_type(traittype_id) ON UPDATE CASCADE ON DELETE RESTRICT,
  value REAL NOT NULL CHECK (value BETWEEN -1.0 AND 1.0),
  last_update TEXT NOT NULL DEFAULT (datetime('now')),
  PRIMARY KEY (person_id, traittype_id)
);

CREATE TABLE moral_code_rule (
  rule_id INTEGER PRIMARY KEY,
  action_type_id INTEGER,
  allow_enum TEXT NOT NULL,
  description TEXT
);

CREATE TABLE person_moral_code (
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  rule_id INTEGER NOT NULL REFERENCES moral_code_rule(rule_id) ON UPDATE CASCADE ON DELETE CASCADE,
  strictness REAL NOT NULL CHECK (strictness BETWEEN 0.0 AND 1.0),
  since_date TEXT NOT NULL,
  PRIMARY KEY (person_id, rule_id)
);

CREATE TABLE person_emotion_log (
  log_id INTEGER PRIMARY KEY,
  person_id INTEGER NOT NULL REFERENCES person(person_id) ON UPDATE CASCADE ON DELETE CASCADE,
  emotion_type TEXT NOT NULL,
  intensity REAL NOT NULL CHECK (intensity BETWEEN 0.0 AND 1.0),
  timestamp TEXT NOT NULL DEFAULT (datetime('now'))
);

CREATE TABLE interaction_priority (
  priority_id INTEGER PRIMARY KEY,
  item_type_id INTEGER REFERENCES item_type(item_type_id) ON UPDATE CASCADE ON DELETE SET NULL,
  asset_type_id INTEGER REFERENCES asset_type(asset_type_id) ON UPDATE CASCADE ON DELETE SET NULL,
  priority_weight REAL NOT NULL,
  description TEXT
);

-- Bảng bổ sung từ code Rust của bạn
CREATE TABLE topo_material (
  material_id INTEGER PRIMARY KEY,
  name TEXT NOT NULL UNIQUE,
  
  -- 7 biến số trạng thái Σ-Topo
  q1_omega REAL NOT NULL DEFAULT 1.0,           -- Độ phức tạp (Complexity/Mass)
  q2_kappa REAL NOT NULL DEFAULT 1.0,           -- Độ cứng (Stiffness)
  q3_tension REAL NOT NULL DEFAULT 0.0,         -- Ứng suất (Stress)
  q4_consciousness REAL NOT NULL DEFAULT 0.0,   -- Ý thức (Consciousness)
  q5_structure REAL NOT NULL DEFAULT 0.0,       -- Cấu trúc Euler (χ)
  q6_size REAL NOT NULL DEFAULT 1.0,            -- Kích thước sợi (L)
  q7_fatigue REAL NOT NULL DEFAULT 0.0,         -- Ký ức mỏi (Memory)
  
  -- Thông số bổ sung
  z0_impedance REAL NOT NULL DEFAULT 376.73,    -- Trở kháng không gian
  lambda_coupling REAL NOT NULL DEFAULT 0.05,   -- Hằng số ghép cặp
  max_tension REAL NOT NULL DEFAULT 100.0,      -- Ngưỡng vỡ
  
  -- Render properties
  base_color_r REAL NOT NULL DEFAULT 0.5,
  base_color_g REAL NOT NULL DEFAULT 0.5,
  base_color_b REAL NOT NULL DEFAULT 0.5,
  scattering REAL NOT NULL DEFAULT 0.5,         -- 1/Ω - độ trong suốt
  glow_threshold REAL NOT NULL DEFAULT 80.0,    -- Ngưỡng phát sáng khi stress cao
  
  created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Link vật liệu vào các loại vật phẩm
ALTER TABLE item_type ADD COLUMN material_id INTEGER REFERENCES topo_material(material_id);
ALTER TABLE asset_type ADD COLUMN material_id INTEGER REFERENCES topo_material(material_id);

-- Index cho tra cứu nhanh
CREATE INDEX idx_topo_material_name ON topo_material(name);

-- Dữ liệu mẫu cho topo_material
INSERT INTO topo_material (name, q1_omega, q2_kappa, q3_tension, q5_structure, max_tension) VALUES
-- Gỗ: mềm, dễ biến dạng
('wood', 0.6, 0.4, 0.0, 1.0, 50.0),

-- Sắt: cứng, nặng
('iron', 7.8, 0.9, 0.0, 2.0, 200.0),

-- Thủy tinh: cứng nhưng giòn
('glass', 2.5, 0.95, 0.0, 0.0, 30.0),

-- Vải: rất mềm, nhẹ
('cloth', 0.2, 0.1, 0.0, -1.0, 10.0),

-- Sinh vật sống (có ý thức)
('living_tissue', 1.0, 0.3, 0.0, 1.0, 40.0);

-- Cập nhật ý thức cho sinh vật
UPDATE topo_material SET q4_consciousness = 1.0 WHERE name = 'living_tissue';

-- Các index hữu ích (giữ nguyên từ schema gốc, bỏ spatial index)
CREATE INDEX idx_person_location ON person (current_location_id);
CREATE INDEX idx_event_timestamp ON event (timestamp);
CREATE INDEX idx_travel_departure ON travel_log (departure_time);
CREATE INDEX idx_memory_person_time ON ai_memory (person_id, timestamp DESC);
CREATE INDEX idx_entity_stat_update ON entity_stat (owner_type, owner_id, last_update);
CREATE INDEX idx_person_current_region ON person (current_region_id);
CREATE INDEX idx_inventory_owner ON inventory (owner_type, owner_id);
CREATE INDEX idx_account_owner ON account (owner_type, owner_id);
CREATE INDEX idx_transaction_date ON transaction_ledger (tx_date);
CREATE INDEX idx_emotion_person_time ON person_emotion_log (person_id, timestamp DESC);
CREATE INDEX idx_ai_blackboard_person ON ai_blackboard (person_id);
CREATE INDEX idx_residency_housing ON residency (housing_id);
CREATE INDEX idx_workplace_location ON workplace (location_id);
CREATE INDEX idx_event_location ON event (location_id);
CREATE INDEX idx_travel_person ON travel_log (person_id);
CREATE INDEX idx_wildlife_location ON wildlife_habitat (location_id);