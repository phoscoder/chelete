use crate::database::DbState;
use crate::import::{CsvMapping, CsvPreview, ImportResult, parse_csv_preview, parse_csv_rows};
use rusqlite::params;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Account {
    pub id: String,
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub balance: i64,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_active: bool,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub parent_id: Option<String>,
    pub category_type: String,
    pub icon: Option<String>,
    pub color: Option<String>,
    pub sort_order: i32,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Transaction {
    pub id: String,
    pub account_id: String,
    pub category_id: Option<String>,
    pub transaction_type: String,
    pub amount: i64,
    pub currency: String,
    pub description: String,
    pub merchant: Option<String>,
    pub notes: Option<String>,
    pub transaction_date: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Overview {
    pub total_balance: i64,
    pub total_income: i64,
    pub total_expenses: i64,
    pub accounts: Vec<Account>,
    pub recent_transactions: Vec<Transaction>,
    pub category_spending: Vec<CategorySpending>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CategorySpending {
    pub category_id: String,
    pub category_name: String,
    pub spent: i64,
    pub budget_limit: Option<i64>,
}

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Subscription {
    pub id: String,
    pub name: String,
    pub amount: i64,
    pub currency: String,
    pub frequency: String,
    pub category_id: Option<String>,
    pub account_id: Option<String>,
    pub start_date: Option<String>,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateAccountRequest {
    pub name: String,
    pub account_type: String,
    pub currency: String,
    pub balance: i64,
    pub color: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateAccountRequest {
    pub id: String,
    pub name: Option<String>,
    pub account_type: Option<String>,
    pub currency: Option<String>,
    pub balance: Option<i64>,
    pub color: Option<String>,
    pub icon: Option<String>,
    pub is_active: Option<bool>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateTransactionRequest {
    pub account_id: String,
    pub category_id: Option<String>,
    pub transaction_type: String,
    pub amount: i64,
    pub currency: String,
    pub description: String,
    pub merchant: Option<String>,
    pub notes: Option<String>,
    pub transaction_date: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateTransactionRequest {
    pub id: String,
    pub account_id: Option<String>,
    pub category_id: Option<Option<String>>,
    pub transaction_type: Option<String>,
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub description: Option<String>,
    pub merchant: Option<Option<String>>,
    pub notes: Option<Option<String>>,
    pub transaction_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateCategoryRequest {
    pub name: String,
    pub parent_id: Option<String>,
    pub category_type: String,
    pub icon: Option<String>,
    pub color: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateCategoryRequest {
    pub id: String,
    pub name: Option<String>,
    pub parent_id: Option<Option<String>>,
    pub category_type: Option<String>,
    pub icon: Option<Option<String>>,
    pub color: Option<Option<String>>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct CreateSubscriptionRequest {
    pub name: String,
    pub amount: i64,
    pub currency: String,
    pub frequency: String,
    pub category_id: Option<String>,
    pub account_id: Option<String>,
    pub start_date: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct UpdateSubscriptionRequest {
    pub id: String,
    pub name: Option<String>,
    pub amount: Option<i64>,
    pub currency: Option<String>,
    pub frequency: Option<String>,
    pub category_id: Option<Option<String>>,
    pub account_id: Option<Option<String>>,
    pub start_date: Option<Option<String>>,
    pub is_active: Option<bool>,
}

fn generate_id() -> String {
    uuid::Uuid::new_v4().to_string()
}

// ── Accounts ─────────────────────────────────────────────────────

pub fn get_accounts(state: &DbState) -> Result<Vec<Account>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, account_type, currency, balance, color, icon, is_active, sort_order, created_at, updated_at
             FROM accounts WHERE deleted_at IS NULL ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;

    let accounts = stmt
        .query_map([], |row| {
            Ok(Account {
                id: row.get(0)?,
                name: row.get(1)?,
                account_type: row.get(2)?,
                currency: row.get(3)?,
                balance: row.get(4)?,
                color: row.get(5)?,
                icon: row.get(6)?,
                is_active: row.get::<_, i32>(7)? == 1,
                sort_order: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(accounts)
}

pub fn create_account(
    state: &DbState,
    request: CreateAccountRequest,
) -> Result<Account, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let id = generate_id();

    conn.execute(
        "INSERT INTO accounts (id, name, account_type, currency, balance, color, icon)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![
            id,
            request.name,
            request.account_type,
            request.currency,
            request.balance,
            request.color,
            request.icon,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(Account {
        id,
        name: request.name,
        account_type: request.account_type,
        currency: request.currency,
        balance: request.balance,
        color: request.color,
        icon: request.icon,
        is_active: true,
        sort_order: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn update_account(
    state: &DbState,
    request: UpdateAccountRequest,
) -> Result<Account, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(name) = &request.name {
        conn.execute(
            "UPDATE accounts SET name = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![name, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(account_type) = &request.account_type {
        conn.execute(
            "UPDATE accounts SET account_type = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![account_type, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(balance) = request.balance {
        conn.execute(
            "UPDATE accounts SET balance = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![balance, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(is_active) = request.is_active {
        conn.execute(
            "UPDATE accounts SET is_active = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![is_active as i32, request.id],
        )
        .map_err(|e| e.to_string())?;
    }

    let account = get_account_by_id(&conn, &request.id)?;
    Ok(account)
}

/// Deletes the account along with its transactions, so they stop counting
/// towards totals. Subscriptions billed to it are kept but unlinked.
pub fn delete_account(state: &DbState, id: String) -> Result<(), String> {
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE accounts SET deleted_at = datetime('now') WHERE id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE transactions SET deleted_at = datetime('now') WHERE account_id = ?1 AND deleted_at IS NULL",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE subscriptions SET account_id = NULL, updated_at = datetime('now') WHERE account_id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

/// How many live transactions belong to an account.
pub fn count_account_transactions(state: &DbState, id: &str) -> Result<usize, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.query_row(
        "SELECT COUNT(*) FROM transactions WHERE account_id = ?1 AND deleted_at IS NULL",
        params![id],
        |row| row.get::<_, i64>(0),
    )
    .map(|n| n as usize)
    .map_err(|e| e.to_string())
}

fn get_account_by_id(conn: &rusqlite::Connection, id: &str) -> Result<Account, String> {
    conn.query_row(
        "SELECT id, name, account_type, currency, balance, color, icon, is_active, sort_order, created_at, updated_at
         FROM accounts WHERE id = ?1 AND deleted_at IS NULL",
        params![id],
        |row| {
            Ok(Account {
                id: row.get(0)?,
                name: row.get(1)?,
                account_type: row.get(2)?,
                currency: row.get(3)?,
                balance: row.get(4)?,
                color: row.get(5)?,
                icon: row.get(6)?,
                is_active: row.get::<_, i32>(7)? == 1,
                sort_order: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

// ── Transactions ─────────────────────────────────────────────────

pub fn get_transactions(state: &DbState) -> Result<Vec<Transaction>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date, created_at, updated_at
             FROM transactions WHERE deleted_at IS NULL ORDER BY transaction_date DESC, created_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let transactions = stmt
        .query_map([], |row| {
            Ok(Transaction {
                id: row.get(0)?,
                account_id: row.get(1)?,
                category_id: row.get(2)?,
                transaction_type: row.get(3)?,
                amount: row.get(4)?,
                currency: row.get(5)?,
                description: row.get(6)?,
                merchant: row.get(7)?,
                notes: row.get(8)?,
                transaction_date: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(transactions)
}

pub fn create_transaction(
    state: &DbState,
    request: CreateTransactionRequest,
) -> Result<Transaction, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let id = generate_id();

    conn.execute(
        "INSERT INTO transactions (id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
        params![
            id,
            request.account_id,
            request.category_id,
            request.transaction_type,
            request.amount,
            request.currency,
            request.description,
            request.merchant,
            request.notes,
            request.transaction_date,
        ],
    )
    .map_err(|e| e.to_string())?;

    // Update account balance
    let balance_change = if request.transaction_type == "income" {
        request.amount
    } else {
        -request.amount
    };
    conn.execute(
        "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
        params![balance_change, request.account_id],
    )
    .map_err(|e| e.to_string())?;

    Ok(Transaction {
        id,
        account_id: request.account_id,
        category_id: request.category_id,
        transaction_type: request.transaction_type,
        amount: request.amount,
        currency: request.currency,
        description: request.description,
        merchant: request.merchant,
        notes: request.notes,
        transaction_date: request.transaction_date,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    })
}

/// Mobile money accounts (Ecocash and friends) take a fee on payments and
/// transfers that the confirmation SMS only reveals through the balance left.
pub fn charges_apply(account: &Account) -> bool {
    account.account_type == "mobile_money" || account.name.to_lowercase().contains("ecocash")
}

/// The fee taken when `spent` leaves `left` out of `balance`, or `None` when
/// `left` is more than the payment could have left behind.
pub fn charges_from_balance_left(balance: i64, spent: i64, left: i64) -> Option<i64> {
    let charges = balance - spent - left;
    (charges >= 0).then_some(charges)
}

pub fn update_transaction(
    state: &DbState,
    request: UpdateTransactionRequest,
) -> Result<Transaction, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    // Get old transaction for balance adjustment
    let old = get_transaction_by_id(&conn, &request.id)?;

    // Moving to another account, or changing the amount or type, shifts balances.
    let amount = request.amount.unwrap_or(old.amount);
    let new_type = request.transaction_type.as_deref().unwrap_or(old.transaction_type.as_str());
    let account_id = request.account_id.as_deref().unwrap_or(&old.account_id);
    if amount != old.amount || new_type != old.transaction_type || account_id != old.account_id {
        // Reverse old balance change
        let old_change = if old.transaction_type == "income" {
            -old.amount
        } else {
            old.amount
        };
        conn.execute(
            "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
            params![old_change, old.account_id],
        )
        .map_err(|e| e.to_string())?;

        // Apply new balance change
        let new_change = if new_type == "income" { amount } else { -amount };
        conn.execute(
            "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
            params![new_change, account_id],
        )
        .map_err(|e| e.to_string())?;
    }

    // Update fields
    if let Some(account_id) = &request.account_id {
        conn.execute(
            "UPDATE transactions SET account_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![account_id, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(category_id) = &request.category_id {
        conn.execute(
            "UPDATE transactions SET category_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![category_id, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(transaction_type) = &request.transaction_type {
        conn.execute(
            "UPDATE transactions SET transaction_type = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![transaction_type, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(amount) = request.amount {
        conn.execute(
            "UPDATE transactions SET amount = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![amount, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(description) = &request.description {
        conn.execute(
            "UPDATE transactions SET description = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![description, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(merchant) = &request.merchant {
        conn.execute(
            "UPDATE transactions SET merchant = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![merchant, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(notes) = &request.notes {
        conn.execute(
            "UPDATE transactions SET notes = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![notes, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(transaction_date) = &request.transaction_date {
        conn.execute(
            "UPDATE transactions SET transaction_date = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![transaction_date, request.id],
        )
        .map_err(|e| e.to_string())?;
    }

    get_transaction_by_id(&conn, &request.id)
}

pub fn delete_transaction(state: &DbState, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    delete_transactions_inner(&conn, &[id])
}

pub fn delete_transactions(state: &DbState, ids: Vec<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    delete_transactions_inner(&conn, &ids)
}

fn delete_transactions_inner(conn: &rusqlite::Connection, ids: &[String]) -> Result<(), String> {
    if ids.is_empty() {
        return Ok(());
    }

    let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
    let in_clause = placeholders.join(",");

    let mut stmt = conn
        .prepare(&format!(
            "SELECT id, account_id, transaction_type, amount FROM transactions WHERE id IN ({}) AND deleted_at IS NULL",
            in_clause
        ))
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(rusqlite::params_from_iter(ids.iter()), |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    for (id, account_id, transaction_type, amount) in rows {
        let change = if transaction_type == "income" {
            -amount
        } else {
            amount
        };
        conn.execute(
            "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
            params![change, account_id],
        )
        .map_err(|e| e.to_string())?;

        conn.execute(
            "UPDATE transactions SET deleted_at = datetime('now') WHERE id = ?1",
            params![id],
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn get_transaction_by_id(
    conn: &rusqlite::Connection,
    id: &str,
) -> Result<Transaction, String> {
    conn.query_row(
        "SELECT id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date, created_at, updated_at
         FROM transactions WHERE id = ?1 AND deleted_at IS NULL",
        params![id],
        |row| {
            Ok(Transaction {
                id: row.get(0)?,
                account_id: row.get(1)?,
                category_id: row.get(2)?,
                transaction_type: row.get(3)?,
                amount: row.get(4)?,
                currency: row.get(5)?,
                description: row.get(6)?,
                merchant: row.get(7)?,
                notes: row.get(8)?,
                transaction_date: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

// ── Categories ───────────────────────────────────────────────────

pub fn get_categories(state: &DbState) -> Result<Vec<Category>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, parent_id, category_type, icon, color, sort_order, created_at, updated_at
             FROM categories WHERE deleted_at IS NULL ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;

    let categories = stmt
        .query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                category_type: row.get(3)?,
                icon: row.get(4)?,
                color: row.get(5)?,
                sort_order: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(categories)
}

pub fn create_category(
    state: &DbState,
    request: CreateCategoryRequest,
) -> Result<Category, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let id = generate_id();

    conn.execute(
        "INSERT INTO categories (id, name, parent_id, category_type, icon, color)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        params![
            id,
            request.name,
            request.parent_id,
            request.category_type,
            request.icon,
            request.color,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(Category {
        id,
        name: request.name,
        parent_id: request.parent_id,
        category_type: request.category_type,
        icon: request.icon,
        color: request.color,
        sort_order: 0,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn update_category(
    state: &DbState,
    request: UpdateCategoryRequest,
) -> Result<Category, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(name) = &request.name {
        conn.execute(
            "UPDATE categories SET name = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![name, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(category_type) = &request.category_type {
        conn.execute(
            "UPDATE categories SET category_type = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![category_type, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(icon) = &request.icon {
        conn.execute(
            "UPDATE categories SET icon = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![icon, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(color) = &request.color {
        conn.execute(
            "UPDATE categories SET color = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![color, request.id],
        )
        .map_err(|e| e.to_string())?;
    }

    let category = get_category_by_id(&conn, &request.id)?;
    Ok(category)
}

pub fn delete_category(state: &DbState, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE categories SET deleted_at = datetime('now') WHERE id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

fn get_category_by_id(conn: &rusqlite::Connection, id: &str) -> Result<Category, String> {
    conn.query_row(
        "SELECT id, name, parent_id, category_type, icon, color, sort_order, created_at, updated_at
         FROM categories WHERE id = ?1 AND deleted_at IS NULL",
        params![id],
        |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                category_type: row.get(3)?,
                icon: row.get(4)?,
                color: row.get(5)?,
                sort_order: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

// ── Overview ─────────────────────────────────────────────────────

pub fn get_overview(state: &DbState) -> Result<Overview, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    // Total balance from all active accounts
    let total_balance: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(balance), 0) FROM accounts WHERE deleted_at IS NULL AND is_active = 1",
            [],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Current month income/expenses
    let current_month = chrono::Utc::now().format("%Y-%m").to_string();
    let total_income: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM transactions WHERE deleted_at IS NULL AND transaction_type = 'income' AND transaction_date LIKE ?1",
            params![format!("{}%", current_month)],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    let total_expenses: i64 = conn
        .query_row(
            "SELECT COALESCE(SUM(amount), 0) FROM transactions WHERE deleted_at IS NULL AND transaction_type = 'expense' AND transaction_date LIKE ?1",
            params![format!("{}%", current_month)],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    // Accounts
    let mut stmt = conn
        .prepare(
            "SELECT id, name, account_type, currency, balance, color, icon, is_active, sort_order, created_at, updated_at
             FROM accounts WHERE deleted_at IS NULL AND is_active = 1 ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;
    let accounts = stmt
        .query_map([], |row| {
            Ok(Account {
                id: row.get(0)?,
                name: row.get(1)?,
                account_type: row.get(2)?,
                currency: row.get(3)?,
                balance: row.get(4)?,
                color: row.get(5)?,
                icon: row.get(6)?,
                is_active: row.get::<_, i32>(7)? == 1,
                sort_order: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    // Recent transactions
    let mut stmt = conn
        .prepare(
            "SELECT id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date, created_at, updated_at
             FROM transactions WHERE deleted_at IS NULL ORDER BY transaction_date DESC, created_at DESC LIMIT 10",
        )
        .map_err(|e| e.to_string())?;
    let recent_transactions = stmt
        .query_map([], |row| {
            Ok(Transaction {
                id: row.get(0)?,
                account_id: row.get(1)?,
                category_id: row.get(2)?,
                transaction_type: row.get(3)?,
                amount: row.get(4)?,
                currency: row.get(5)?,
                description: row.get(6)?,
                merchant: row.get(7)?,
                notes: row.get(8)?,
                transaction_date: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    // Category spending for current month
    let mut stmt = conn
        .prepare(
            "SELECT c.id, c.name, COALESCE(SUM(t.amount), 0)
             FROM categories c
             LEFT JOIN transactions t ON t.category_id = c.id
                 AND t.deleted_at IS NULL
                 AND t.transaction_type = 'expense'
                 AND t.transaction_date LIKE ?1
             WHERE c.deleted_at IS NULL AND c.category_type = 'expense'
             GROUP BY c.id
             ORDER BY SUM(t.amount) DESC",
        )
        .map_err(|e| e.to_string())?;
    let category_spending = stmt
        .query_map(params![format!("{}%", current_month)], |row| {
            Ok(CategorySpending {
                category_id: row.get(0)?,
                category_name: row.get(1)?,
                spent: row.get(2)?,
                budget_limit: None,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    drop(stmt);

    Ok(Overview {
        total_balance,
        total_income,
        total_expenses,
        accounts,
        recent_transactions,
        category_spending,
    })
}

// ── Subscriptions ────────────────────────────────────────────────

pub fn get_subscriptions(state: &DbState) -> Result<Vec<Subscription>, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let mut stmt = conn
        .prepare(
            "SELECT id, name, amount, currency, frequency, category_id, account_id, start_date, is_active, created_at, updated_at
             FROM subscriptions WHERE deleted_at IS NULL ORDER BY name",
        )
        .map_err(|e| e.to_string())?;

    let subscriptions = stmt
        .query_map([], |row| {
            Ok(Subscription {
                id: row.get(0)?,
                name: row.get(1)?,
                amount: row.get(2)?,
                currency: row.get(3)?,
                frequency: row.get(4)?,
                category_id: row.get(5)?,
                account_id: row.get(6)?,
                start_date: row.get(7)?,
                is_active: row.get::<_, i32>(8)? == 1,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(subscriptions)
}

pub fn create_subscription(
    state: &DbState,
    request: CreateSubscriptionRequest,
) -> Result<Subscription, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    let id = generate_id();

    conn.execute(
        "INSERT INTO subscriptions (id, name, amount, currency, frequency, category_id, account_id, start_date)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![
            id,
            request.name,
            request.amount,
            request.currency,
            request.frequency,
            request.category_id,
            request.account_id,
            request.start_date,
        ],
    )
    .map_err(|e| e.to_string())?;

    Ok(Subscription {
        id,
        name: request.name,
        amount: request.amount,
        currency: request.currency,
        frequency: request.frequency,
        category_id: request.category_id,
        account_id: request.account_id,
        start_date: request.start_date,
        is_active: true,
        created_at: chrono::Utc::now().to_rfc3339(),
        updated_at: chrono::Utc::now().to_rfc3339(),
    })
}

pub fn update_subscription(
    state: &DbState,
    request: UpdateSubscriptionRequest,
) -> Result<Subscription, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;

    if let Some(name) = &request.name {
        conn.execute(
            "UPDATE subscriptions SET name = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![name, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(amount) = request.amount {
        conn.execute(
            "UPDATE subscriptions SET amount = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![amount, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(currency) = &request.currency {
        conn.execute(
            "UPDATE subscriptions SET currency = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![currency, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(frequency) = &request.frequency {
        conn.execute(
            "UPDATE subscriptions SET frequency = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![frequency, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(category_id) = &request.category_id {
        conn.execute(
            "UPDATE subscriptions SET category_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![category_id, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(account_id) = &request.account_id {
        conn.execute(
            "UPDATE subscriptions SET account_id = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![account_id, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(start_date) = &request.start_date {
        conn.execute(
            "UPDATE subscriptions SET start_date = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![start_date, request.id],
        )
        .map_err(|e| e.to_string())?;
    }
    if let Some(is_active) = request.is_active {
        let active = if is_active { 1 } else { 0 };
        conn.execute(
            "UPDATE subscriptions SET is_active = ?1, updated_at = datetime('now') WHERE id = ?2",
            params![active, request.id],
        )
        .map_err(|e| e.to_string())?;
    }

    get_subscription_by_id(&conn, &request.id)
}

pub fn delete_subscription(state: &DbState, id: String) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    conn.execute(
        "UPDATE subscriptions SET deleted_at = datetime('now') WHERE id = ?1",
        params![id],
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn delete_subscriptions(state: &DbState, ids: Vec<String>) -> Result<(), String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    if ids.is_empty() {
        return Ok(());
    }
    let placeholders: Vec<String> = ids.iter().map(|_| "?".to_string()).collect();
    let in_clause = placeholders.join(",");
    conn.execute(
        &format!("UPDATE subscriptions SET deleted_at = datetime('now') WHERE id IN ({}) AND deleted_at IS NULL", in_clause),
        rusqlite::params_from_iter(ids.iter()),
    )
    .map_err(|e| e.to_string())?;
    Ok(())
}

pub fn transfer(
    state: &DbState,
    from_account_id: String,
    to_account_id: String,
    amount: i64,
    currency: String,
    notes: Option<String>,
) -> Result<(), String> {
    if from_account_id == to_account_id {
        return Err("Source and destination accounts must be different.".to_string());
    }
    if amount <= 0 {
        return Err("Amount must be greater than zero.".to_string());
    }

    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let now = chrono::Utc::now().format("%Y-%m-%d").to_string();

    let from_name: String = tx
        .query_row(
            "SELECT name FROM accounts WHERE id = ?1 AND deleted_at IS NULL",
            params![from_account_id.clone()],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;
    let to_name: String = tx
        .query_row(
            "SELECT name FROM accounts WHERE id = ?1 AND deleted_at IS NULL",
            params![to_account_id.clone()],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    let description = format!("Transfer to {}", to_name);
    let reverse_description = format!("Transfer from {}", from_name);
    let note = notes.unwrap_or_default();

    // Withdraw from source
    tx.execute(
        "INSERT INTO transactions (id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date)
         VALUES (?1, ?2, NULL, 'expense', ?3, ?4, ?5, NULL, ?6, ?7)",
        params![
            generate_id(),
            from_account_id,
            amount,
            currency,
            description,
            note.clone(),
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    // Deposit to destination
    tx.execute(
        "INSERT INTO transactions (id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date)
         VALUES (?1, ?2, NULL, 'income', ?3, ?4, ?5, NULL, ?6, ?7)",
        params![
            generate_id(),
            to_account_id,
            amount,
            currency,
            reverse_description,
            note,
            now,
        ],
    )
    .map_err(|e| e.to_string())?;

    // Update balances directly to keep them consistent
    tx.execute(
        "UPDATE accounts SET balance = balance - ?1, updated_at = datetime('now') WHERE id = ?2",
        params![amount, from_account_id],
    )
    .map_err(|e| e.to_string())?;
    tx.execute(
        "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
        params![amount, to_account_id],
    )
    .map_err(|e| e.to_string())?;

    tx.commit().map_err(|e| e.to_string())?;
    Ok(())
}

fn get_subscription_by_id(conn: &rusqlite::Connection, id: &str) -> Result<Subscription, String> {
    conn.query_row(
        "SELECT id, name, amount, currency, frequency, category_id, account_id, start_date, is_active, created_at, updated_at
         FROM subscriptions WHERE id = ?1 AND deleted_at IS NULL",
        params![id],
        |row| {
            Ok(Subscription {
                id: row.get(0)?,
                name: row.get(1)?,
                amount: row.get(2)?,
                currency: row.get(3)?,
                frequency: row.get(4)?,
                category_id: row.get(5)?,
                account_id: row.get(6)?,
                start_date: row.get(7)?,
                is_active: row.get::<_, i32>(8)? == 1,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        },
    )
    .map_err(|e| e.to_string())
}

// ── Import ───────────────────────────────────────────────────────

pub fn preview_csv_import(
    path: String,
    mapping: CsvMapping,
) -> Result<CsvPreview, String> {
    parse_csv_preview(&path, &mapping)
}

pub fn import_transactions(
    state: &DbState,
    path: String,
    mapping: CsvMapping,
    options: ImportOptions,
) -> Result<ImportResult, String> {
    let rows = parse_csv_rows(&path, &mapping)?;

    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;

    let accounts = load_accounts(&tx)?;
    let categories = load_categories(&tx)?;
    let mut existing = load_existing_transactions(&tx)?;

    let mut imported = 0usize;
    let mut skipped = 0usize;
    let mut errors = Vec::new();

    for row in rows {
        if !row.errors.is_empty() {
            errors.push(format!(
                "Row {}: {}",
                row.row_index,
                row.errors.join("; ")
            ));
            continue;
        }

        let Some(account_id) = resolve_account(&row, &mapping, &accounts, &options) else {
            errors.push(format!("Row {}: no account selected.", row.row_index));
            continue;
        };

        let category_id = resolve_category(&row, &mapping, &categories);
        let transaction_type = resolve_transaction_type(&row, &mapping);
        let Some(transaction_type) = transaction_type else {
            errors.push(format!(
                "Row {}: could not determine transaction type.",
                row.row_index
            ));
            continue;
        };

        let Some(date) = row.date.clone() else {
            errors.push(format!("Row {}: date is required.", row.row_index));
            continue;
        };

        let Some(description) = row.description.clone() else {
            errors.push(format!(
                "Row {}: description is required.",
                row.row_index
            ));
            continue;
        };

        let Some(amount_cents) = row.amount_cents else {
            errors.push(format!("Row {}: amount is required.", row.row_index));
            continue;
        };

        if options.skip_duplicates && is_duplicate(&account_id, &date, amount_cents, &description, &existing) {
            skipped += 1;
            continue;
        }

        let id = generate_id();
        let currency = row.currency.clone().unwrap_or_else(|| options.default_currency.clone().unwrap_or_else(|| "USD".to_string()));

        tx.execute(
            "INSERT INTO transactions (id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![
                id,
                account_id,
                category_id,
                transaction_type,
                amount_cents,
                currency,
                description,
                row.merchant,
                row.notes,
                date,
            ],
        ).map_err(|e| e.to_string())?;

        let balance_change = if transaction_type == "income" {
            amount_cents
        } else {
            -amount_cents
        };
        tx.execute(
            "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
            params![balance_change, account_id],
        ).map_err(|e| e.to_string())?;

        // Later rows in the same file are duplicates of this one too.
        existing.push((account_id, date, amount_cents, description));
        imported += 1;
    }

    tx.commit().map_err(|e| e.to_string())?;

    Ok(ImportResult {
        imported,
        skipped,
        errors,
    })
}

#[derive(Debug, Serialize, Deserialize)]
pub struct ImportOptions {
    pub default_account_id: Option<String>,
    pub default_category_id: Option<String>,
    pub default_currency: Option<String>,
    pub skip_duplicates: bool,
}

fn load_accounts(tx: &rusqlite::Transaction) -> Result<Vec<(String, String)>, String> {
    let mut stmt = tx
        .prepare("SELECT id, name FROM accounts WHERE deleted_at IS NULL")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn load_categories(tx: &rusqlite::Transaction) -> Result<Vec<(String, String, String)>, String> {
    let mut stmt = tx
        .prepare("SELECT id, name, category_type FROM categories WHERE deleted_at IS NULL")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn load_existing_transactions(
    tx: &rusqlite::Transaction,
) -> Result<Vec<(String, String, i64, String)>, String> {
    let mut stmt = tx
        .prepare("SELECT account_id, transaction_date, amount, description FROM transactions WHERE deleted_at IS NULL")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
            ))
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(rows)
}

fn resolve_account(
    row: &crate::import::ParsedRow,
    mapping: &CsvMapping,
    accounts: &[(String, String)],
    options: &ImportOptions,
) -> Option<String> {
    // Mapped account column takes precedence.
    if let Some(name) = row.account.as_deref() {
        let lower = name.to_lowercase();
        if let Some((id, _)) = accounts.iter().find(|(_, n)| n.to_lowercase() == lower) {
            return Some(id.clone());
        }
    }
    // Default account from mapping.
    mapping.default_account_id.clone().or_else(|| options.default_account_id.clone())
}

fn resolve_category(
    row: &crate::import::ParsedRow,
    mapping: &CsvMapping,
    categories: &[(String, String, String)],
) -> Option<String> {
    if let Some(name) = row.category.as_deref() {
        let lower = name.to_lowercase();
        if let Some((id, _, _)) = categories.iter().find(|(_, n, _)| n.to_lowercase() == lower) {
            return Some(id.clone());
        }
    }
    mapping.default_category_id.clone()
}

fn resolve_transaction_type(
    row: &crate::import::ParsedRow,
    _mapping: &CsvMapping,
) -> Option<String> {
    if let Some(t) = row.transaction_type.as_deref() {
        let normalized = t.trim().to_lowercase();
        if normalized == "income" {
            return Some("income".to_string());
        } else if normalized == "expense" {
            return Some("expense".to_string());
        }
    }

    // If the amount came from a dedicated income/expense column, infer type from it.
    match row.amount_source {
        Some(crate::import::AmountSource::IncomeColumn) => Some("income".to_string()),
        Some(crate::import::AmountSource::ExpenseColumn) => Some("expense".to_string()),
        _ => None,
    }
}

fn is_duplicate(
    account_id: &str,
    date: &str,
    amount_cents: i64,
    description: &str,
    existing: &[(String, String, i64, String)],
) -> bool {
    let desc = description.trim().to_lowercase();
    existing.iter().any(|(aid, d, a, de)| {
        aid == account_id && d == date && *a == amount_cents && de.trim().to_lowercase() == desc
    })
}

// ── Export ───────────────────────────────────────────────────────

#[derive(Debug, Serialize, Deserialize)]
pub struct ExportData {
    pub accounts: Vec<Account>,
    pub categories: Vec<Category>,
    pub transactions: Vec<Transaction>,
    pub subscriptions: Vec<Subscription>,
}

// ── Restore ──────────────────────────────────────────────────────

/// What restoring a Chelete export adds (or would add, on a dry run).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RestoreSummary {
    pub new_accounts: Vec<String>,
    pub new_categories: usize,
    pub transactions: usize,
    pub duplicates: usize,
    pub new_subscriptions: usize,
}

fn account_is_empty(tx: &rusqlite::Transaction, id: &str) -> Result<bool, String> {
    tx.query_row(
        "SELECT NOT EXISTS (SELECT 1 FROM transactions WHERE account_id = ?1 AND deleted_at IS NULL)",
        params![id],
        |row| row.get(0),
    )
    .map_err(|e| e.to_string())
}

/// The export in `path`, if it is one of Chelete's own.
pub fn read_export(path: &str) -> Option<ExportData> {
    let text = std::fs::read_to_string(path).ok()?;
    serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()
}

/// Bring a Chelete export into this database as a backup: accounts and
/// categories are matched by name and created when missing, so every
/// transaction lands in its own account with its own category. With
/// `dry_run` nothing is kept, which gives exact counts for the review step.
pub fn restore_export(state: &DbState, data: &ExportData, skip_duplicates: bool, dry_run: bool) -> Result<RestoreSummary, String> {
    use std::collections::HashMap;
    let mut conn = state.0.lock().map_err(|e| e.to_string())?;
    let tx = conn.transaction().map_err(|e| e.to_string())?;
    let mut summary = RestoreSummary::default();
    let key = |s: &str| s.trim().to_lowercase();

    // Accounts. A new account takes the exported balance as it stands, which
    // already includes its transactions; existing accounts move with each one.
    let existing_accounts: HashMap<String, String> = load_accounts(&tx)?.into_iter().map(|(id, name)| (key(&name), id)).collect();
    let mut account_ids: HashMap<&str, String> = HashMap::new();
    let mut fresh_accounts = std::collections::HashSet::new();
    for a in &data.accounts {
        let id = match existing_accounts.get(&key(&a.name)) {
            // An existing account with nothing in it yet is restored whole,
            // balance included, as if it were new.
            Some(id) if account_is_empty(&tx, id)? => {
                tx.execute(
                    "UPDATE accounts SET balance = ?1, updated_at = datetime('now') WHERE id = ?2",
                    params![a.balance, id],
                )
                .map_err(|e| e.to_string())?;
                fresh_accounts.insert(id.clone());
                id.clone()
            }
            Some(id) => id.clone(),
            None => {
                let id = generate_id();
                tx.execute(
                    "INSERT INTO accounts (id, name, account_type, currency, balance, color, icon, is_active, sort_order)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                    params![id, a.name, a.account_type, a.currency, a.balance, a.color, a.icon, a.is_active as i32, a.sort_order],
                )
                .map_err(|e| e.to_string())?;
                summary.new_accounts.push(a.name.clone());
                fresh_accounts.insert(id.clone());
                id
            }
        };
        account_ids.insert(a.id.as_str(), id);
    }

    // Categories, parents before children so parent ids resolve.
    let existing_categories: HashMap<(String, String), String> =
        load_categories(&tx)?.into_iter().map(|(id, name, kind)| ((key(&name), kind), id)).collect();
    let mut category_ids: HashMap<&str, String> = HashMap::new();
    let mut ordered: Vec<&Category> = data.categories.iter().collect();
    ordered.sort_by_key(|c| c.parent_id.is_some());
    for c in ordered {
        let id = match existing_categories.get(&(key(&c.name), c.category_type.clone())) {
            Some(id) => id.clone(),
            None => {
                let id = generate_id();
                let parent = c.parent_id.as_deref().and_then(|p| category_ids.get(p)).cloned();
                tx.execute(
                    "INSERT INTO categories (id, name, parent_id, category_type, icon, color, sort_order)
                     VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                    params![id, c.name, parent, c.category_type, c.icon, c.color, c.sort_order],
                )
                .map_err(|e| e.to_string())?;
                summary.new_categories += 1;
                id
            }
        };
        category_ids.insert(c.id.as_str(), id);
    }

    // Transactions. Each row already here can stand for one row of the
    // export, so restoring twice adds nothing while transactions that really
    // do repeat in the export (two identical transfers on a day) all come back.
    let mut existing: HashMap<(String, String, i64, String), usize> = HashMap::new();
    for (account, date, amount, description) in load_existing_transactions(&tx)? {
        *existing.entry((account, date, amount, key(&description))).or_default() += 1;
    }
    for t in &data.transactions {
        let Some(account_id) = account_ids.get(t.account_id.as_str()).cloned() else {
            return Err(format!("The export is incomplete: transaction \"{}\" belongs to an account it does not include.", t.description));
        };
        if skip_duplicates {
            let seen = (account_id.clone(), t.transaction_date.clone(), t.amount, key(&t.description));
            if let Some(count) = existing.get_mut(&seen).filter(|c| **c > 0) {
                *count -= 1;
                summary.duplicates += 1;
                continue;
            }
        }
        let category_id = t.category_id.as_deref().and_then(|c| category_ids.get(c)).cloned();
        tx.execute(
            "INSERT INTO transactions (id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![generate_id(), account_id, category_id, t.transaction_type, t.amount, t.currency, t.description, t.merchant, t.notes, t.transaction_date],
        )
        .map_err(|e| e.to_string())?;
        if !fresh_accounts.contains(&account_id) {
            let change = if t.transaction_type == "income" { t.amount } else { -t.amount };
            tx.execute(
                "UPDATE accounts SET balance = balance + ?1, updated_at = datetime('now') WHERE id = ?2",
                params![change, account_id],
            )
            .map_err(|e| e.to_string())?;
        }
        summary.transactions += 1;
    }

    // Subscriptions, matched by name.
    let mut names: std::collections::HashSet<String> = {
        let mut stmt = tx.prepare("SELECT name FROM subscriptions WHERE deleted_at IS NULL").map_err(|e| e.to_string())?;
        let names = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(|e| e.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|e| e.to_string())?;
        names.iter().map(|n| key(n)).collect()
    };
    for sub in &data.subscriptions {
        if !names.insert(key(&sub.name)) {
            continue;
        }
        let account_id = sub.account_id.as_deref().and_then(|a| account_ids.get(a)).cloned();
        let category_id = sub.category_id.as_deref().and_then(|c| category_ids.get(c)).cloned();
        tx.execute(
            "INSERT INTO subscriptions (id, name, amount, currency, frequency, category_id, account_id, start_date, is_active)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![generate_id(), sub.name, sub.amount, sub.currency, sub.frequency, category_id, account_id, sub.start_date, sub.is_active as i32],
        )
        .map_err(|e| e.to_string())?;
        summary.new_subscriptions += 1;
    }

    if dry_run {
        tx.rollback().map_err(|e| e.to_string())?;
    } else {
        tx.commit().map_err(|e| e.to_string())?;
    }
    Ok(summary)
}

pub fn write_export_file(path: String, contents: String) -> Result<(), String> {
    std::fs::write(&path, contents).map_err(|e| format!("Failed to write file: {}", e))?;
    Ok(())
}

pub fn export_data(state: &DbState) -> Result<ExportData, String> {
    let conn = state.0.lock().map_err(|e| e.to_string())?;
    Ok(ExportData {
        accounts: load_accounts_for_export(&conn)?,
        categories: load_categories_for_export(&conn)?,
        transactions: load_transactions_for_export(&conn)?,
        subscriptions: load_subscriptions_for_export(&conn)?,
    })
}

fn load_accounts_for_export(conn: &rusqlite::Connection) -> Result<Vec<Account>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, account_type, currency, balance, color, icon, is_active, sort_order, created_at, updated_at
             FROM accounts WHERE deleted_at IS NULL ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;

    let accounts = stmt
        .query_map([], |row| {
            Ok(Account {
                id: row.get(0)?,
                name: row.get(1)?,
                account_type: row.get(2)?,
                currency: row.get(3)?,
                balance: row.get(4)?,
                color: row.get(5)?,
                icon: row.get(6)?,
                is_active: row.get::<_, i32>(7)? == 1,
                sort_order: row.get(8)?,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(accounts)
}

fn load_categories_for_export(conn: &rusqlite::Connection) -> Result<Vec<Category>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, parent_id, category_type, icon, color, sort_order, created_at, updated_at
             FROM categories WHERE deleted_at IS NULL ORDER BY sort_order",
        )
        .map_err(|e| e.to_string())?;

    let categories = stmt
        .query_map([], |row| {
            Ok(Category {
                id: row.get(0)?,
                name: row.get(1)?,
                parent_id: row.get(2)?,
                category_type: row.get(3)?,
                icon: row.get(4)?,
                color: row.get(5)?,
                sort_order: row.get(6)?,
                created_at: row.get(7)?,
                updated_at: row.get(8)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(categories)
}

fn load_transactions_for_export(conn: &rusqlite::Connection) -> Result<Vec<Transaction>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, account_id, category_id, transaction_type, amount, currency, description, merchant, notes, transaction_date, created_at, updated_at
             FROM transactions WHERE deleted_at IS NULL ORDER BY transaction_date DESC, created_at DESC",
        )
        .map_err(|e| e.to_string())?;
    let transactions = stmt
        .query_map([], |row| {
            Ok(Transaction {
                id: row.get(0)?,
                account_id: row.get(1)?,
                category_id: row.get(2)?,
                transaction_type: row.get(3)?,
                amount: row.get(4)?,
                currency: row.get(5)?,
                description: row.get(6)?,
                merchant: row.get(7)?,
                notes: row.get(8)?,
                transaction_date: row.get(9)?,
                created_at: row.get(10)?,
                updated_at: row.get(11)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;
    Ok(transactions)
}

fn load_subscriptions_for_export(conn: &rusqlite::Connection) -> Result<Vec<Subscription>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT id, name, amount, currency, frequency, category_id, account_id, start_date, is_active, created_at, updated_at
             FROM subscriptions WHERE deleted_at IS NULL ORDER BY name",
        )
        .map_err(|e| e.to_string())?;

    let subscriptions = stmt
        .query_map([], |row| {
            Ok(Subscription {
                id: row.get(0)?,
                name: row.get(1)?,
                amount: row.get(2)?,
                currency: row.get(3)?,
                frequency: row.get(4)?,
                category_id: row.get(5)?,
                account_id: row.get(6)?,
                start_date: row.get(7)?,
                is_active: row.get::<_, i32>(8)? == 1,
                created_at: row.get(9)?,
                updated_at: row.get(10)?,
            })
        })
        .map_err(|e| e.to_string())?
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| e.to_string())?;

    Ok(subscriptions)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::import::CsvMapping;
    use rusqlite::Connection;
    use std::sync::Mutex;

    fn seeded() -> DbState {
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        crate::database::run_migrations(&conn).unwrap();
        crate::seed::seed_database(&conn).unwrap();
        DbState(Mutex::new(conn))
    }

    #[test]
    fn charges_are_what_the_balance_left_does_not_explain() {
        assert_eq!(charges_from_balance_left(100_00, 20_00, 79_40), Some(60));
        assert_eq!(charges_from_balance_left(100_00, 20_00, 80_00), Some(0));
        assert_eq!(charges_from_balance_left(100_00, 20_00, 81_00), None);
    }

    #[test]
    fn charges_apply_to_mobile_money_and_ecocash_accounts() {
        let mut account = get_accounts(&seeded()).unwrap().remove(0);
        account.account_type = "bank".into();
        account.name = "Checking".into();
        assert!(!charges_apply(&account));
        account.name = "My EcoCash".into();
        assert!(charges_apply(&account));
        account.name = "Wallet".into();
        account.account_type = "mobile_money".into();
        assert!(charges_apply(&account));
    }

    fn csv(name: &str, body: &str) -> String {
        let dir = std::env::temp_dir().join(format!("chelete-cmd-{name}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("in.csv");
        std::fs::write(&path, body).unwrap();
        path.to_string_lossy().to_string()
    }

    fn mapping_for(path: &str, account_id: &str) -> CsvMapping {
        let preview = crate::import::parse_csv_preview(path, &CsvMapping::default()).unwrap();
        let mut mapping = CsvMapping::from_headers(&preview.headers);
        mapping.default_account_id = Some(account_id.to_string());
        mapping
    }

    fn options(account_id: &str, skip: bool) -> ImportOptions {
        ImportOptions {
            default_account_id: Some(account_id.into()),
            default_category_id: None,
            default_currency: Some("USD".into()),
            skip_duplicates: skip,
        }
    }

    #[test]
    fn an_export_restores_into_an_empty_database_with_its_accounts_and_categories() {
        let source = seeded();
        let mut data = export_data(&source).unwrap();
        // The same coffee twice in one day is two real transactions.
        let repeat = data.transactions[0].clone();
        data.transactions.push(repeat);
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA foreign_keys=ON;").unwrap();
        crate::database::run_migrations(&conn).unwrap();
        let target = DbState(Mutex::new(conn));

        // One account already exists, empty: it is filled, not duplicated.
        let first = &data.accounts[0];
        create_account(&target, CreateAccountRequest { name: first.name.to_uppercase(), account_type: first.account_type.clone(), currency: first.currency.clone(), balance: 0, color: None, icon: None }).unwrap();

        let plan = restore_export(&target, &data, true, true).unwrap();
        assert_eq!(plan.transactions, data.transactions.len());
        assert!(get_transactions(&target).unwrap().is_empty(), "a dry run keeps nothing");

        let done = restore_export(&target, &data, true, false).unwrap();
        assert_eq!(done, plan, "the dry run predicts the real one");
        assert_eq!(done.new_accounts.len(), data.accounts.len() - 1, "the existing account is matched by name");
        assert_eq!(get_accounts(&target).unwrap().len(), data.accounts.len());
        let accounts = get_accounts(&target).unwrap();
        for a in &data.accounts {
            let restored = accounts.iter().find(|r| r.name.eq_ignore_ascii_case(&a.name)).unwrap();
            assert_eq!(restored.balance, a.balance, "{} keeps its balance", a.name);
        }
        let name_of = |db: &DbState, id: &str| get_accounts(db).unwrap().into_iter().find(|a| a.id == id).unwrap().name.to_lowercase();
        let category_of = |db: &DbState, id: &Option<String>| id.as_ref().map(|id| get_categories(db).unwrap().into_iter().find(|c| &c.id == id).unwrap().name);
        assert_eq!(done.duplicates, 0, "a repeat inside the export is kept");
        let mut before: Vec<_> = data.transactions.iter().map(|t| (t.description.clone(), name_of(&source, &t.account_id), category_of(&source, &t.category_id))).collect();
        let mut after: Vec<_> = get_transactions(&target).unwrap().iter().map(|t| (t.description.clone(), name_of(&target, &t.account_id), category_of(&target, &t.category_id))).collect();
        before.sort();
        after.sort();
        assert_eq!(before, after, "every transaction keeps its account and category");

        let again = restore_export(&target, &data, true, false).unwrap();
        assert_eq!((again.transactions, again.duplicates), (0, data.transactions.len()), "restoring twice adds nothing");
        assert!(again.new_accounts.is_empty() && again.new_categories == 0 && again.new_subscriptions == 0);
    }

    #[test]
    fn a_json_export_imports_back_as_the_same_transactions() {
        let db = seeded();
        let data = export_data(&db).unwrap();
        assert!(!data.transactions.is_empty());
        let dir = std::env::temp_dir().join(format!("chelete-cmd-json-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("chelete-export.json");
        std::fs::write(&path, crate::export::export_to_json(&data).unwrap()).unwrap();
        let path = path.to_string_lossy().to_string();

        let account = get_accounts(&db).unwrap().remove(0);
        let mapping = mapping_for(&path, &account.id);
        let preview = crate::import::parse_csv_preview(&path, &mapping).unwrap();
        assert_eq!(preview.format, crate::import::FileFormat::Json);
        assert_eq!(preview.total_rows, data.transactions.len());
        assert!(preview.rows.iter().all(|r| r.errors.is_empty()), "{:?}", preview.rows.iter().find(|r| !r.errors.is_empty()));

        // Every row matches a transaction already in the database: same date,
        // amount, description and account, so the round trip is lossless.
        let result = import_transactions(&db, path, mapping, options(&account.id, true)).unwrap();
        assert_eq!((result.imported, result.skipped), (0, data.transactions.len()), "{:?}", result.errors);
    }

    const REPEATS: &str = "Date,Description,Debit,Credit\n2026-03-01,Coffee,4.50,\n2026-03-01,Coffee,4.50,\n2026-03-02,Salary,,2000.00\n";

    #[test]
    fn import_skips_repeats_within_the_same_file() {
        let db = seeded();
        let account = get_accounts(&db).unwrap().remove(0);
        let path = csv("within", REPEATS);
        let result = import_transactions(&db, path.clone(), mapping_for(&path, &account.id), options(&account.id, true)).unwrap();
        assert_eq!((result.imported, result.skipped), (2, 1));
        let after = get_accounts(&db).unwrap().into_iter().find(|a| a.id == account.id).unwrap();
        assert_eq!(after.balance, account.balance - 450 + 200000, "only one coffee hit the balance");
    }

    #[test]
    fn import_skips_rows_already_in_the_database() {
        let db = seeded();
        let account = get_accounts(&db).unwrap().remove(0);
        let path = csv("existing", REPEATS);
        let m = mapping_for(&path, &account.id);
        import_transactions(&db, path.clone(), m.clone(), options(&account.id, true)).unwrap();
        let again = import_transactions(&db, path, m, options(&account.id, true)).unwrap();
        assert_eq!((again.imported, again.skipped), (0, 3));
    }

    #[test]
    fn import_without_skipping_keeps_every_row() {
        let db = seeded();
        let account = get_accounts(&db).unwrap().remove(0);
        let before = get_transactions(&db).unwrap().len();
        let path = csv("keepall", REPEATS);
        let result = import_transactions(&db, path.clone(), mapping_for(&path, &account.id), options(&account.id, false)).unwrap();
        assert_eq!((result.imported, result.skipped), (3, 0));
        assert_eq!(get_transactions(&db).unwrap().len(), before + 3);
    }

    #[test]
    fn same_row_on_a_different_account_is_not_a_duplicate() {
        let db = seeded();
        let accounts = get_accounts(&db).unwrap();
        let path = csv("twoaccounts", "Date,Description,Debit,Credit\n2026-03-01,Coffee,4.50,\n");
        let first = import_transactions(&db, path.clone(), mapping_for(&path, &accounts[0].id), options(&accounts[0].id, true)).unwrap();
        let second = import_transactions(&db, path.clone(), mapping_for(&path, &accounts[1].id), options(&accounts[1].id, true)).unwrap();
        assert_eq!((first.imported, second.imported), (1, 1));
    }

    fn new_txn(account_id: &str, kind: &str, amount: i64) -> CreateTransactionRequest {
        CreateTransactionRequest {
            account_id: account_id.into(),
            category_id: None,
            transaction_type: kind.into(),
            amount,
            currency: "USD".into(),
            description: "t".into(),
            merchant: None,
            notes: None,
            transaction_date: "2026-03-01".into(),
        }
    }

    fn balance(db: &DbState, id: &str) -> i64 {
        get_accounts(db).unwrap().into_iter().find(|a| a.id == id).unwrap().balance
    }

    #[test]
    fn transactions_move_the_account_balance_and_deleting_reverses_it() {
        let db = seeded();
        let id = get_accounts(&db).unwrap().remove(0).id;
        let start = balance(&db, &id);
        let expense = create_transaction(&db, new_txn(&id, "expense", 1000)).unwrap();
        let income = create_transaction(&db, new_txn(&id, "income", 2500)).unwrap();
        assert_eq!(balance(&db, &id), start - 1000 + 2500);
        delete_transactions(&db, vec![expense.id, income.id]).unwrap();
        assert_eq!(balance(&db, &id), start);
    }

    #[test]
    fn editing_an_amount_adjusts_the_balance_by_the_difference() {
        let db = seeded();
        let id = get_accounts(&db).unwrap().remove(0).id;
        let t = create_transaction(&db, new_txn(&id, "expense", 1000)).unwrap();
        let after_create = balance(&db, &id);
        update_transaction(
            &db,
            UpdateTransactionRequest {
                id: t.id,
                account_id: None,
                category_id: None,
                transaction_type: None,
                amount: Some(1600),
                currency: None,
                description: None,
                merchant: None,
                notes: None,
                transaction_date: None,
            },
        )
        .unwrap();
        assert_eq!(balance(&db, &id), after_create - 600);
    }

    #[test]
    fn moving_a_transaction_to_another_account_moves_its_amount() {
        let db = seeded();
        let accounts = get_accounts(&db).unwrap();
        let (a, b) = (accounts[0].id.clone(), accounts[1].id.clone());
        let t = create_transaction(&db, new_txn(&a, "expense", 1000)).unwrap();
        let (sa, sb) = (balance(&db, &a), balance(&db, &b));
        // The edit form sends every field, so the amount and type come back unchanged.
        update_transaction(
            &db,
            UpdateTransactionRequest {
                id: t.id.clone(),
                account_id: Some(b.clone()),
                category_id: None,
                transaction_type: Some("expense".into()),
                amount: Some(1000),
                currency: None,
                description: None,
                merchant: None,
                notes: None,
                transaction_date: None,
            },
        )
        .unwrap();
        assert_eq!((balance(&db, &a), balance(&db, &b)), (sa + 1000, sb - 1000));
        delete_transactions(&db, vec![t.id]).unwrap();
        assert_eq!((balance(&db, &a), balance(&db, &b)), (sa + 1000, sb), "deleting refunds the account it is on");
    }

    #[test]
    fn transfer_moves_money_and_rejects_the_same_account() {
        let db = seeded();
        let accounts = get_accounts(&db).unwrap();
        let (a, b) = (accounts[0].id.clone(), accounts[1].id.clone());
        let (sa, sb) = (balance(&db, &a), balance(&db, &b));
        transfer(&db, a.clone(), b.clone(), 700, "USD".into(), None).unwrap();
        assert_eq!((balance(&db, &a), balance(&db, &b)), (sa - 700, sb + 700));
        assert!(transfer(&db, a.clone(), a, 100, "USD".into(), None).is_err());
    }

    #[test]
    fn deleted_accounts_and_categories_disappear_from_lists() {
        let db = seeded();
        let account = get_accounts(&db).unwrap().remove(0);
        delete_account(&db, account.id.clone()).unwrap();
        assert!(get_accounts(&db).unwrap().iter().all(|a| a.id != account.id));
        let category = get_categories(&db).unwrap().remove(0);
        delete_category(&db, category.id.clone()).unwrap();
        assert!(get_categories(&db).unwrap().iter().all(|c| c.id != category.id));
    }

    #[test]
    fn overview_totals_match_the_transactions() {
        let db = seeded();
        let overview = get_overview(&db).unwrap();
        let accounts_total: i64 = get_accounts(&db).unwrap().iter().map(|a| a.balance).sum();
        assert_eq!(overview.total_balance, accounts_total);
        assert!(overview.total_income > 0 && overview.total_expenses > 0);
    }

    /// The seeded account with the most transactions.
    fn busiest_account(db: &DbState) -> String {
        let txs = get_transactions(db).unwrap();
        get_accounts(db)
            .unwrap()
            .into_iter()
            .max_by_key(|a| txs.iter().filter(|t| t.account_id == a.id).count())
            .unwrap()
            .id
    }

    #[test]
    fn deleting_an_account_hides_its_transactions() {
        let db = seeded();
        let id = busiest_account(&db);
        let before = get_transactions(&db).unwrap();
        let owned = before.iter().filter(|t| t.account_id == id).count();
        assert!(owned > 0, "seed gives the account some transactions");
        assert_eq!(count_account_transactions(&db, &id).unwrap(), owned);

        delete_account(&db, id.clone()).unwrap();

        let after = get_transactions(&db).unwrap();
        assert_eq!(after.len(), before.len() - owned);
        assert!(after.iter().all(|t| t.account_id != id));
        assert!(get_overview(&db).unwrap().recent_transactions.iter().all(|t| t.account_id != id));
        assert_eq!(count_account_transactions(&db, &id).unwrap(), 0);
    }

    #[test]
    fn deleting_an_account_keeps_its_subscriptions_unlinked() {
        let db = seeded();
        let id = busiest_account(&db);
        let sub = create_subscription(
            &db,
            CreateSubscriptionRequest {
                name: "Streaming".into(),
                amount: 999,
                currency: "USD".into(),
                frequency: "monthly".into(),
                category_id: None,
                account_id: Some(id.clone()),
                start_date: None,
            },
        )
        .unwrap();

        delete_account(&db, id).unwrap();

        let kept = get_subscriptions(&db).unwrap().into_iter().find(|s| s.id == sub.id).expect("subscription kept");
        assert_eq!(kept.account_id, None);
    }

    #[test]
    fn migrations_clean_up_accounts_deleted_the_old_way() {
        let db = seeded();
        let id = busiest_account(&db);
        {
            let conn = db.0.lock().unwrap();
            conn.execute("UPDATE accounts SET deleted_at = datetime('now') WHERE id = ?1", params![id]).unwrap();
            crate::database::run_migrations(&conn).unwrap();
        }
        assert!(get_transactions(&db).unwrap().iter().all(|t| t.account_id != id));
    }
}
