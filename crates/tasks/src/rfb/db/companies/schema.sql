-----
-- Companies DB – TABLES ONLY (indexes created separately after data load)
-----

PRAGMA journal_mode = OFF;
PRAGMA synchronous = OFF;
PRAGMA locking_mode = EXCLUSIVE;
PRAGMA temp_store = MEMORY;
PRAGMA page_size = 4096;
PRAGMA foreign_keys = OFF;

CREATE TABLE countries (
    code TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL
) STRICT;

CREATE TABLE cities (
    code TEXT NOT NULL PRIMARY KEY,
    name TEXT NOT NULL
) STRICT;

CREATE TABLE economic_activities (
    code TEXT NOT NULL PRIMARY KEY,
    description TEXT NOT NULL
) STRICT;

CREATE TABLE legal_natures (
    code TEXT NOT NULL PRIMARY KEY,
    description TEXT NOT NULL
) STRICT;

CREATE TABLE qualifications (
    code TEXT NOT NULL PRIMARY KEY,
    description TEXT NOT NULL
) STRICT;

CREATE TABLE reasons (
    code TEXT NOT NULL PRIMARY KEY,
    description TEXT NOT NULL
) STRICT;

CREATE TABLE companies (
    company_code TEXT NOT NULL PRIMARY KEY,
    legal_name TEXT NOT NULL,
    legal_nature_code TEXT NOT NULL,
    responsible_qualification_code TEXT NOT NULL,
    capital REAL NOT NULL,
    size INTEGER,
    federative_entity TEXT,
    FOREIGN KEY (legal_nature_code) REFERENCES legal_natures(code),
    FOREIGN KEY (responsible_qualification_code) REFERENCES qualifications(code)
) STRICT;

CREATE TABLE branches (
    company_code TEXT NOT NULL,
    branch_code TEXT NOT NULL,
    is_headquarters INTEGER NOT NULL,
    trade_name TEXT,
    status INTEGER NOT NULL,
    status_date TEXT NOT NULL,
    status_reason_code TEXT,
    foreign_city_name TEXT,
    country_code TEXT,
    start_date TEXT NOT NULL,
    street_type TEXT,
    street TEXT,
    number TEXT,
    complement TEXT,
    neighborhood TEXT,
    zip_code TEXT,
    state_code TEXT NOT NULL,
    city_code TEXT NOT NULL,
    phone_area_code_1 TEXT,
    phone_number_1 TEXT,
    phone_area_code_2 TEXT,
    phone_number_2 TEXT,
    fax_area_code TEXT,
    fax_number TEXT,
    email TEXT,
    special_status TEXT,
    special_status_date TEXT,
    PRIMARY KEY (company_code, branch_code),
    FOREIGN KEY (company_code) REFERENCES companies(company_code),
    FOREIGN KEY (country_code) REFERENCES countries(code),
    FOREIGN KEY (city_code) REFERENCES cities(code)
) STRICT;

CREATE TABLE branches_economic_activities (
    company_code TEXT NOT NULL,
    branch_code TEXT NOT NULL,
    economic_activity_code TEXT NOT NULL,
    sequence INTEGER NOT NULL,
    PRIMARY KEY (company_code, branch_code, economic_activity_code, sequence),
    FOREIGN KEY (company_code, branch_code) REFERENCES branches(company_code, branch_code),
    FOREIGN KEY (economic_activity_code) REFERENCES economic_activities(code)
) STRICT;

CREATE TABLE simples_status (
    company_code TEXT NOT NULL PRIMARY KEY,
    is_simples INTEGER,
    simples_start_date TEXT,
    simples_end_date TEXT,
    is_mei INTEGER,
    mei_start_date TEXT,
    mei_end_date TEXT,
    FOREIGN KEY (company_code) REFERENCES companies(company_code)
) STRICT;

CREATE TABLE stakeholders (
    id INTEGER NOT NULL PRIMARY KEY AUTOINCREMENT,
    company_code TEXT NOT NULL,
    type INTEGER NOT NULL,
    name TEXT NOT NULL,
    document TEXT NOT NULL,
    qualification_code TEXT NOT NULL,
    entry_date TEXT NOT NULL,
    country_code TEXT,
    representative_document TEXT,
    representative_name TEXT,
    representative_qualification_code TEXT,
    age_group INTEGER,
    FOREIGN KEY (company_code) REFERENCES companies(company_code),
    FOREIGN KEY (qualification_code) REFERENCES qualifications(code),
    FOREIGN KEY (representative_qualification_code) REFERENCES qualifications(code),
    FOREIGN KEY (country_code) REFERENCES countries(code)
) STRICT;
