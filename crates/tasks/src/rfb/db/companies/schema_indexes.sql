-----
-- Companies DB – INDEXES (created AFTER all data is loaded)
-----

-- For looking up specific CNPJs directly
CREATE INDEX IF NOT EXISTS idx_branches_full_cnpj ON branches(company_code, branch_code);

-- Filter by Active Status (status = 2 is "Ativa" in RFB)
CREATE INDEX IF NOT EXISTS idx_branches_status ON branches(status);

-- Filter by Location (State and City)
CREATE INDEX IF NOT EXISTS idx_branches_location ON branches(state_code, city_code);

-- Filter by Industry (CNAE)
CREATE INDEX IF NOT EXISTS idx_branches_economic_activities
    ON branches_economic_activities(economic_activity_code, sequence);

-- Filter by Name (e.g. by LIKE)
CREATE INDEX IF NOT EXISTS idx_companies_legal_name
    ON companies(legal_name COLLATE NOCASE);
CREATE INDEX IF NOT EXISTS idx_branches_trade_name
    ON branches(trade_name COLLATE NOCASE);

-----
-- Companies DB – FTS (created AFTER all data is loaded)
-----

CREATE VIRTUAL TABLE company_search USING fts5(
    company_code UNINDEXED,  -- We only need this to join back to the main tables
    branch_code UNINDEXED,
    legal_name,
    trade_name,
    tokenize="unicode61 remove_diacritics 1"
);
