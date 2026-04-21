use rusqlite::Transaction;

pub struct TransactionGuard<'a> {
    tx: Option<Transaction<'a>>,
}

impl<'a> TransactionGuard<'a> {
    pub fn new(tx: Transaction<'a>) -> Self {
        Self { tx: Some(tx) }
    }

    pub fn get(&mut self) -> &mut Transaction<'a> {
        self.tx.as_mut().unwrap()
    }

    pub fn commit(&mut self) -> rusqlite::Result<()> {
        self.tx.take().unwrap().commit()
    }

    pub fn rollback(mut self) -> rusqlite::Result<()> {
        self.tx.take().unwrap().rollback()
    }
}

impl Drop for TransactionGuard<'_> {
    fn drop(&mut self) {
        if let Some(tx) = self.tx.take() {
            let _ = tx.rollback();
        }
    }
}
