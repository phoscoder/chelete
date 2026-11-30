use super::widgets::*;
use chelete_lib::commands::{self, Account, Category, ExportData, ImportOptions, RestoreSummary};
use chelete_lib::database::DbState;
use chelete_lib::format::format_money;
use chelete_lib::import::session::{
    flag_duplicates, is_valid_for_preview, missing_for_preview, set_column, type_label, SavedMappings,
};
use chelete_lib::import::source::read_table;
use chelete_lib::import::{parse_csv_preview, parse_csv_rows, CsvField, CsvMapping, CsvPreview, FileFormat, ImportResult, ParsedRow};
use gpui_kit::base::input::InputState;
use gpui_kit::base::CheckboxState;
use gpui_kit::{
    div, prelude::*, rems, Context, Entity, EventEmitter, IntoElement, PathPromptOptions, Render,
    Subscription, Window,
};
use super::kit::{table_frame, table_head, table_row, alert, button, input, select, ActivePalette as _, ButtonVariant, ChoiceState, Status, ChoiceStateExt as _, Disableable as _};
use std::path::PathBuf;
use std::sync::Arc;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Stage {
    Mapping,
    Preview,
    Result,
}

#[derive(Clone, Debug)]
pub enum CsvImportEvent {
    /// Closed after an import ran; the list should reload.
    Done,
    Cancel,
}

/// Import errors with the same message, together: "Row 3: bad date" lines
/// become ("bad date", ["3", ...]), in order of first appearance.
fn group_errors(errors: &[String]) -> Vec<(String, Vec<String>)> {
    let mut groups: Vec<(String, Vec<String>)> = Vec::new();
    for e in errors {
        let (row, message) = match e.strip_prefix("Row ").and_then(|r| r.split_once(": ")) {
            Some((row, message)) => (Some(row.to_string()), message.to_string()),
            None => (None, e.clone()),
        };
        match groups.iter_mut().find(|(m, _)| *m == message) {
            Some((_, rows)) => rows.extend(row),
            None => groups.push((message, row.into_iter().collect())),
        }
    }
    groups
}

/// "Row 4", "Rows 1, 2 and 5", "179 rows: 1, 2, 3, 4, 5 and 174 more".
fn describe_rows(rows: &[String]) -> String {
    const SHOWN: usize = 5;
    match rows {
        [one] => format!("Row {one}"),
        _ if rows.len() <= SHOWN => {
            let words: Vec<&str> = rows.iter().map(String::as_str).collect();
            format!("Rows {}", join_words(&words))
        }
        _ => format!("{} rows: {} and {} more", rows.len(), rows[..SHOWN].join(", "), rows.len() - SHOWN),
    }
}

/// "a", "a and b", "a, b and c".
fn join_words(words: &[&str]) -> String {
    match words {
        [] => String::new(),
        [one] => one.to_string(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

fn categories(n: usize) -> String {
    format!("{n} {}", if n == 1 { "category" } else { "categories" })
}

fn transactions(n: usize) -> String {
    format!("{n} {}", if n == 1 { "transaction" } else { "transactions" })
}

fn field_options() -> Vec<(String, String)> {
    let mut items = vec![(String::new(), "— not mapped —".to_string())];
    items.extend(
        CsvField::all()
            .iter()
            .map(|f| (field_value(*f).to_string(), f.label().to_string())),
    );
    items
}

fn field_value(field: CsvField) -> &'static str {
    match field {
        CsvField::Date => "date",
        CsvField::Description => "description",
        CsvField::Merchant => "merchant",
        CsvField::Amount => "amount",
        CsvField::IncomeAmount => "income_amount",
        CsvField::ExpenseAmount => "expense_amount",
        CsvField::Type => "type",
        CsvField::Category => "category",
        CsvField::Account => "account",
        CsvField::Currency => "currency",
        CsvField::Notes => "notes",
        CsvField::Ignore => "ignore",
    }
}

fn field_from_value(value: &str) -> Option<CsvField> {
    CsvField::all().iter().copied().find(|f| field_value(*f) == value)
}

/// What the chosen file holds, shown above the column mapping.
#[derive(Clone, Debug)]
struct FileSummary {
    name: String,
    format: FileFormat,
    rows: usize,
}

/// Counts over every row of the file, not just the preview rows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RowTotals {
    pub valid: usize,
    pub duplicates: usize,
    pub with_errors: usize,
}

pub struct CsvImportDialog {
    db: Arc<DbState>,
    stage: Stage,
    path: Option<String>,
    file: Option<FileSummary>,
    /// A Chelete export, restored as a backup instead of column-mapped, and
    /// what restoring it would add.
    backup: Option<(ExportData, RestoreSummary)>,
    /// What the restore did, for the result headline.
    restored: Option<RestoreSummary>,
    /// The first non-blank value of each column, beside its mapping.
    samples: Vec<String>,
    totals: RowTotals,
    mapping: CsvMapping,
    preview: Option<CsvPreview>,
    duplicates: Vec<bool>,
    result: Option<ImportResult>,
    error: Option<String>,
    skip_duplicates: bool,
    column_choices: Vec<(String, Entity<ChoiceState>)>,
    account: Entity<ChoiceState>,
    category: Entity<ChoiceState>,
    default_type: Entity<ChoiceState>,
    debit_alias: Entity<ChoiceState>,
    credit_alias: Entity<ChoiceState>,
    currency: Entity<InputState>,
    accounts: Vec<Account>,
    categories: Vec<Category>,
    saved: SavedMappings,
    saved_path: PathBuf,
    syncing: bool,
    focus: ModalFocus,
    _subs: Vec<Subscription>,
}

impl EventEmitter<CsvImportEvent> for CsvImportDialog {}

impl CsvImportDialog {
    pub fn new(
        db: Arc<DbState>,
        accounts: Vec<Account>,
        categories: Vec<Category>,
        saved_path: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let mut account_items = vec![(String::new(), "None".to_string())];
        account_items.extend(accounts.iter().map(|a| (a.id.clone(), a.name.clone())));
        let mut category_items = vec![(String::new(), "None".to_string())];
        category_items.extend(categories.iter().map(|c| (c.id.clone(), format!("{} ({})", c.name, c.category_type))));
        let type_items = || vec![("expense".to_string(), "Expense".to_string()), ("income".to_string(), "Income".to_string())];
        let account = choice(account_items, Some(""), window, cx);
        let category = choice(category_items, Some(""), window, cx);
        let default_type = choice(
            vec![(String::new(), "None".into()), ("expense".into(), "Expense".into()), ("income".into(), "Income".into())],
            Some(""),
            window,
            cx,
        );
        let debit_alias = choice(type_items(), Some("expense"), window, cx);
        let credit_alias = choice(type_items(), Some("income"), window, cx);
        let currency = text_input_with("USD", "USD", window, cx);
        let mut subs = Vec::new();
        for c in [&account, &category, &default_type, &debit_alias, &credit_alias] {
            subs.push(cx.observe(c, |this, _, cx| this.read_controls(cx)));
        }
        subs.push(cx.observe(&currency, |this, _, cx| this.read_controls(cx)));
        Self {
            saved: SavedMappings::load_from(&saved_path),
            saved_path,
            db,
            stage: Stage::Mapping,
            path: None,
            file: None,
            backup: None,
            restored: None,
            samples: Vec::new(),
            totals: RowTotals::default(),
            mapping: CsvMapping::default(),
            preview: None,
            duplicates: Vec::new(),
            result: None,
            error: None,
            skip_duplicates: true,
            column_choices: Vec::new(),
            account,
            category,
            default_type,
            debit_alias,
            credit_alias,
            currency,
            accounts,
            categories,
            syncing: false,
            focus: ModalFocus::new(cx),
            _subs: subs,
        }
    }

    #[cfg(test)]
    pub fn stage(&self) -> Stage {
        self.stage
    }

    /// Ask for a file with the system dialog, then load it.
    pub fn choose_file(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(PathPromptOptions { files: true, directories: false, multiple: false, prompt: None });
        cx.spawn_in(window, async move |this, cx| {
            if let Ok(Ok(Some(paths))) = picked.await {
                if let Some(path) = paths.into_iter().next() {
                    this.update_in(cx, |this, window, cx| this.load_file(&path.to_string_lossy(), window, cx)).ok();
                }
            }
        })
        .detach();
    }

    pub fn load_file(&mut self, path: &str, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        self.backup = None;
        if let Some(data) = commands::read_export(path) {
            return self.load_backup(path, data, cx);
        }
        let table = match read_table(path) {
            Ok(table) => table,
            Err(e) => {
                self.error = Some(e);
                return cx.notify();
            }
        };
        let headers = table.headers.clone();
        self.samples = (0..headers.len())
            .map(|col| {
                table.records.iter().filter_map(|r| r.get(col)).map(|v| v.trim()).find(|v| !v.is_empty()).unwrap_or("").to_string()
            })
            .collect();
        self.file = Some(FileSummary {
            name: std::path::Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned()),
            format: table.format,
            rows: table.records.len(),
        });
        self.stage = Stage::Mapping;
        self.path = Some(path.to_string());
        self.mapping = self.saved.get(&headers).cloned().unwrap_or_else(|| CsvMapping::from_headers(&headers));
        self.column_choices = headers
            .iter()
            .map(|h| {
                let current = self.mapping.columns.get(h).map(|f| field_value(*f).to_string()).unwrap_or_default();
                let state = choice(field_options(), Some(&current), window, cx);
                let header = h.clone();
                self._subs.push(cx.observe_in(&state, window, move |this, _, window, cx| this.column_changed(&header, window, cx)));
                (h.clone(), state)
            })
            .collect();
        self.apply_mapping_to_controls(window, cx);
        self.refresh_preview();
        cx.notify();
    }

    fn column_changed(&mut self, header: &str, window: &mut Window, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        let Some((_, state)) = self.column_choices.iter().find(|(h, _)| h == header) else {
            return;
        };
        let field = choice_value(state, cx).and_then(|v| field_from_value(&v));
        set_column(&mut self.mapping, header, field);
        self.syncing = true;
        // Assigning a field releases it from any other column; reflect that.
        for (h, state) in &self.column_choices {
            let want = self.mapping.columns.get(h).map(|f| field_value(*f)).unwrap_or("");
            if choice_value(state, cx).as_deref().unwrap_or("") != want {
                let index = field_options().iter().position(|(v, _)| v == want);
                state.update(cx, |s, cx| s.set_selected(index, window, cx));
            }
        }
        self.syncing = false;
        cx.notify();
    }

    /// Copy the mapping's defaults into the controls (after loading a saved mapping).
    fn apply_mapping_to_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.syncing = true;
        let index_of = |items: Vec<String>, wanted: &str| items.iter().position(|v| v == wanted);
        // Every row needs an account; start from the first one rather than none.
        if self.mapping.default_account_id.is_none() {
            self.mapping.default_account_id = self.accounts.first().map(|a| a.id.clone());
        }
        let m = &self.mapping;
        let accounts: Vec<String> = std::iter::once(String::new()).chain(self.accounts.iter().map(|a| a.id.clone())).collect();
        let categories: Vec<String> = std::iter::once(String::new()).chain(self.categories.iter().map(|c| c.id.clone())).collect();
        let pick = |state: &Entity<ChoiceState>, idx: Option<usize>, window: &mut Window, cx: &mut Context<Self>| state.update(cx, |s, cx| s.set_selected(idx, window, cx));
        pick(&self.account, index_of(accounts, m.default_account_id.as_deref().unwrap_or("")), window, cx);
        pick(&self.category, index_of(categories, m.default_category_id.as_deref().unwrap_or("")), window, cx);
        pick(
            &self.default_type,
            index_of(vec![String::new(), "expense".into(), "income".into()], m.default_transaction_type.as_deref().unwrap_or("")),
            window,
            cx,
        );
        let alias = |key: &str, default: &str| m.type_aliases.get(key).cloned().unwrap_or_else(|| default.to_string());
        pick(&self.debit_alias, index_of(vec!["expense".into(), "income".into()], &alias("debit", "expense")), window, cx);
        pick(&self.credit_alias, index_of(vec!["expense".into(), "income".into()], &alias("credit", "income")), window, cx);
        let currency = m.default_currency.clone().unwrap_or_else(|| "USD".into());
        self.currency.update(cx, |s, cx| s.set_value(currency, window, cx));
        self.syncing = false;
    }

    /// Controls -> mapping defaults.
    fn read_controls(&mut self, cx: &mut Context<Self>) {
        if self.syncing {
            return;
        }
        let blank = |v: Option<String>| v.filter(|s| !s.is_empty());
        self.mapping.default_account_id = blank(choice_value(&self.account, cx));
        self.mapping.default_category_id = blank(choice_value(&self.category, cx));
        self.mapping.default_transaction_type = blank(choice_value(&self.default_type, cx));
        let currency = text_of(&self.currency, cx).to_uppercase();
        self.mapping.default_currency = Some(if currency.is_empty() { "USD".into() } else { currency });
        for (key, state) in [("debit", &self.debit_alias), ("credit", &self.credit_alias)] {
            if let Some(to) = choice_value(state, cx) {
                self.mapping.type_aliases.insert(key.to_string(), to);
            }
        }
        cx.notify();
    }

    fn load_backup(&mut self, path: &str, data: ExportData, cx: &mut Context<Self>) {
        match commands::restore_export(&self.db, &data, self.skip_duplicates, true) {
            Ok(plan) => {
                self.file = Some(FileSummary {
                    name: std::path::Path::new(path).file_name().map_or_else(|| path.to_string(), |n| n.to_string_lossy().into_owned()),
                    format: FileFormat::Json,
                    rows: data.transactions.len(),
                });
                self.path = Some(path.to_string());
                self.column_choices.clear();
                self.stage = Stage::Mapping;
                self.backup = Some((data, plan));
            }
            Err(e) => self.error = Some(e),
        }
        cx.notify();
    }

    /// Restore the loaded Chelete export.
    pub fn restore(&mut self, cx: &mut Context<Self>) {
        let Some((data, _)) = &self.backup else { return };
        match commands::restore_export(&self.db, data, self.skip_duplicates, false) {
            Ok(done) => {
                self.result = Some(ImportResult { imported: done.transactions, skipped: done.duplicates, errors: Vec::new() });
                self.restored = Some(done);
                self.error = None;
                self.stage = Stage::Result;
            }
            Err(e) => self.error = Some(e),
        }
        cx.notify();
    }

    fn backup_stage(&self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let t = cx.palette().clone();
        let Some((data, plan)) = &self.backup else { return div() };
        let line = |text: String| div().flex().gap(rems(0.5)).child(div().text_color(t.success).child("•")).child(text);
        let accounts = if plan.new_accounts.is_empty() {
            format!("All {} accounts already exist; transactions go into them by name.", data.accounts.len())
        } else {
            format!("Creates {}: {}.", plural(plan.new_accounts.len(), "account"), plan.new_accounts.join(", "))
        };
        let mut list = div().flex().flex_col().gap(rems(0.375)).child(line(accounts));
        if plan.new_categories > 0 {
            list = list.child(line(format!("Adds {}.", categories(plan.new_categories))));
        }
        list = list.child(line(match plan.duplicates {
            0 => format!("Adds {}.", transactions(plan.transactions)),
            d => format!("Adds {}; {} already here and skipped.", transactions(plan.transactions), d),
        }));
        if plan.new_subscriptions > 0 {
            list = list.child(line(format!("Adds {}.", plural(plan.new_subscriptions, "subscription"))));
        }
        let nothing = plan.transactions == 0 && plan.new_accounts.is_empty() && plan.new_categories == 0 && plan.new_subscriptions == 0;
        div()
            .flex()
            .flex_col()
            .gap(rems(0.75))
            .child(dim("This is a Chelete backup. Its accounts, categories and subscriptions come with it, so there are no columns to match.", cx))
            .child(table_frame(cx).p(rems(1.)).child(list))
            .when(nothing, |d| d.child(div().text_color(t.secondary).child("Everything in this backup is already here.")))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(rems(0.5))
                    .child(button("csv-cancel-backup", "Cancel", ButtonVariant::Outline, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(CsvImportEvent::Cancel))))
                    .child(
                        button("csv-restore", "Restore Backup", ButtonVariant::Primary, cx)
                            .disabled(nothing)
                            .on_click(cx.listener(|this, _, _, cx| this.restore(cx))),
                    ),
            )
    }

    /// Why a row would have no account on import, if it would not.
    fn account_problem(&self, row: &ParsedRow) -> Option<String> {
        let known = |name: &str| self.accounts.iter().any(|a| a.name.trim().eq_ignore_ascii_case(name.trim()));
        match row.account.as_deref() {
            Some(name) if known(name) => None,
            _ if self.mapping.default_account_id.is_some() => None,
            Some(name) => Some(format!("\"{name}\" is not one of your accounts. Choose a default account.")),
            None => Some("No account. Choose a default account.".to_string()),
        }
    }

    /// Mark rows that would fail on import for want of an account.
    fn check_accounts(&self, rows: &mut [ParsedRow]) {
        for row in rows {
            if let Some(problem) = self.account_problem(row) {
                row.errors.push(problem);
            }
        }
    }

    /// What the mapping still lacks, including somewhere to put the rows.
    fn missing(&self) -> Vec<&'static str> {
        let mut missing = missing_for_preview(&self.mapping);
        if self.accounts.is_empty() {
            missing.push("an account (add one under Accounts first)");
        } else if self.mapping.default_account_id.is_none() && self.mapping.field_column(CsvField::Account).is_none() {
            missing.push("a default account");
        }
        missing
    }

    fn refresh_preview(&mut self) {
        let Some(path) = self.path.clone() else { return };
        match parse_csv_preview(&path, &self.mapping) {
            Ok(mut preview) => {
                self.check_accounts(&mut preview.rows);
                self.duplicates = flag_duplicates(&preview.rows, &self.mapping);
                self.preview = Some(preview);
            }
            Err(e) => self.error = Some(e),
        }
    }

    pub fn is_ready(&self) -> bool {
        self.path.is_some() && is_valid_for_preview(&self.mapping) && self.missing().is_empty()
    }

    pub fn show_preview(&mut self, cx: &mut Context<Self>) {
        if !self.is_ready() {
            return;
        }
        self.error = None;
        self.refresh_preview();
        if let Some(path) = &self.path {
            match parse_csv_rows(path, &self.mapping) {
                Ok(mut rows) => {
                    self.check_accounts(&mut rows);
                    let dups = flag_duplicates(&rows, &self.mapping);
                    let errors = rows.iter().filter(|r| !r.errors.is_empty()).count();
                    let duplicates = rows.iter().zip(&dups).filter(|(r, d)| **d && r.errors.is_empty()).count();
                    self.totals = RowTotals { valid: rows.len() - errors, duplicates, with_errors: errors };
                }
                Err(e) => self.error = Some(e),
            }
        }
        if self.error.is_none() {
            if let Some(p) = &self.preview {
                self.saved.insert(&p.headers, self.mapping.clone());
                // Remembering the mapping is a convenience; failing to write it must not block the import.
                let _ = self.saved.save_to(&self.saved_path);
            }
            self.stage = Stage::Preview;
        }
        cx.notify();
    }

    pub fn import(&mut self, cx: &mut Context<Self>) {
        let Some(path) = self.path.clone() else { return };
        let options = ImportOptions {
            default_account_id: self.mapping.default_account_id.clone(),
            default_category_id: self.mapping.default_category_id.clone(),
            default_currency: self.mapping.default_currency.clone(),
            skip_duplicates: self.skip_duplicates,
        };
        match commands::import_transactions(&self.db, path, self.mapping.clone(), options) {
            Ok(result) => {
                self.result = Some(result);
                self.error = None;
                self.stage = Stage::Result;
            }
            Err(e) => self.error = Some(e),
        }
        cx.notify();
    }

    /// Rows the import will add, across the whole file.
    pub fn ready_count(&self) -> usize {
        if self.skip_duplicates {
            self.totals.valid - self.totals.duplicates
        } else {
            self.totals.valid
        }
    }

    fn mapping_stage(&self, window: &mut Window, cx: &mut Context<Self>) -> gpui_kit::Div {
        let t = cx.palette().clone();
        let has_type = self.mapping.field_column(CsvField::Type).is_some();

        let (radius, _) = t.corner_radius(cx);
        let (title, detail) = match &self.file {
            Some(f) => (
                f.name.clone(),
                format!("{} · {} {}", f.format.label(), f.rows, if f.rows == 1 { "transaction" } else { "transactions" }),
            ),
            None => (
                "Choose a file to import".to_string(),
                "CSV or JSON from your bank, or a JSON export from Chelete.".to_string(),
            ),
        };
        let file_row = div()
            .flex()
            .items_center()
            .justify_between()
            .gap(rems(0.75))
            .p(rems(0.75))
            .border_1()
            .border_color(t.border)
            .rounded(radius)
            .bg(t.surface)
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(rems(0.125))
                    .child(div().font_weight(gpui_kit::FontWeight::BOLD).text_color(t.bright).truncate().child(title))
                    .child(dim(detail, cx)),
            )
            .child(
                button(
                    "csv-choose",
                    if self.file.is_some() { "Choose Another…" } else { "Choose File…" },
                    if self.file.is_some() { ButtonVariant::Outline } else { ButtonVariant::Primary },
                    cx,
                )
                .on_click(cx.listener(|this, _, window, cx| this.choose_file(window, cx))),
            );

        let mut body = div().flex().flex_col().gap(rems(0.75)).child(file_row);
        if self.backup.is_some() {
            return body.child(self.backup_stage(cx));
        }
        if !self.column_choices.is_empty() {
            let mut table = div()
                .id("csv-columns")
                .flex()
                .flex_col()
                .max_h(rems(18.))
                .overflow_y_scroll()
                .border_1()
                .border_color(t.divider())
                .rounded(radius)
                .bg(t.surface)
                .child(
                    table_head(cx)
                        .child(cell(Some(11.), "Column in file"))
                        .child(cell(None, "Example"))
                        .child(cell(Some(14.), "Imports as")),
                );
            let choices = self.column_choices.clone();
            for (i, (header, state)) in choices.iter().enumerate() {
                table = table.child(
                    table_row(cx)
                        .child(cell(Some(11.), div().truncate().child(header.clone())))
                        .child(cell(None, div().truncate().text_color(t.secondary).child(self.samples.get(i).cloned().unwrap_or_default())))
                        .child(cell(Some(14.), select(("csv-col", i), state, window, cx))),
                );
            }
            body = body.child(table);

            let mut defaults = div()
                .flex()
                .flex_wrap()
                .gap(rems(0.5))
                .child(field("Default Account", select("csv-account", &self.account, window, cx), cx))
                .child(field("Default Category", select("csv-category", &self.category, window, cx), cx))
                .child(field("Default Currency", input("csv-currency", &self.currency, window, cx), cx))
                .child(field("Default Type", select("csv-type", &self.default_type, window, cx), cx));
            if has_type {
                defaults = defaults
                    .child(field("Debit means", select("csv-debit", &self.debit_alias, window, cx), cx))
                    .child(field("Credit means", select("csv-credit", &self.credit_alias, window, cx), cx));
            }
            let missing = self.missing();
            let status = if missing.is_empty() {
                div().text_color(t.success).child("Everything needed is mapped. Review the rows next.")
            } else {
                div().text_color(t.warning).child(format!("Still needed: {}.", join_words(&missing)))
            };
            body = body.child(defaults).child(status);
        }
        body.child(
            div()
                .flex()
                .justify_end()
                .gap(rems(0.5))
                .child(button("csv-cancel", "Cancel", ButtonVariant::Outline, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(CsvImportEvent::Cancel))))
                .child(
                    button("csv-preview", "Review", ButtonVariant::Primary, cx)
                        .disabled(!self.is_ready())
                        .on_click(cx.listener(|this, _, _, cx| this.show_preview(cx))),
                ),
        )
    }

    fn preview_stage(&self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let t = cx.palette().clone();
        let Some(preview) = &self.preview else {
            return div();
        };
        let (radius, _) = t.corner_radius(cx);
        let mut table = div().id("csv-preview-rows").flex().flex_col().max_h(rems(20.)).overflow_y_scroll().border_1().border_color(t.divider()).rounded(radius).bg(t.surface).child(
            table_head(cx)
                .child(cell(Some(6.), "Date"))
                .child(cell(None, "Description"))
                .child(cell(Some(7.), "Amount"))
                .child(cell(Some(5.), "Type"))
                .child(cell(Some(8.), "Account"))
                .child(cell(Some(8.), "Category"))
                .child(cell(Some(10.), "Status")),
        );
        for (row, dup) in preview.rows.iter().zip(&self.duplicates) {
            let status = if !row.errors.is_empty() {
                div().text_color(t.danger).child(row.errors.join("; "))
            } else if *dup {
                div().text_color(t.warning).child("Duplicate")
            } else {
                div().text_color(t.success).child("OK")
            };
            table = table.child(
                table_row(cx)
                    .child(cell(Some(6.), row.date.clone().unwrap_or_else(|| "—".into())))
                    .child(cell(None, row.description.clone().unwrap_or_else(|| "—".into())))
                    .child(cell(Some(7.), row.amount_cents.map(format_money).unwrap_or_else(|| "—".into())))
                    .child(cell(Some(5.), type_label(row)))
                    .child(cell(Some(8.), row.account.clone().unwrap_or_else(|| if self.mapping.default_account_id.is_some() { "(default)".into() } else { "—".into() })))
                    .child(cell(Some(8.), row.category.clone().unwrap_or_else(|| if self.mapping.default_category_id.is_some() { "(default)".into() } else { "—".into() })))
                    .child(cell(Some(10.), status)),
            );
        }
        let ready = self.ready_count();
        let screen = cx.entity();
        div()
            .flex()
            .flex_col()
            .gap(rems(0.75))
            .child(self.summary(preview, cx))
            .child(table)
            .child(check(
                "csv-skip-dupes",
                "Skip exact duplicates (same date, amount, description, account)",
                if self.skip_duplicates { CheckboxState::Checked } else { CheckboxState::Unchecked },
                move |_, cx| screen.update(cx, |s, cx| { s.skip_duplicates = !s.skip_duplicates; cx.notify(); }),
                cx,
            ))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(rems(0.5))
                    .child(button("csv-cancel", "Cancel", ButtonVariant::Outline, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(CsvImportEvent::Cancel))))
                    .child(button("csv-back", "Back", ButtonVariant::Outline, cx).on_click(cx.listener(|this, _, _, cx| { this.stage = Stage::Mapping; cx.notify(); })))
                    .child(
                        button("csv-import", format!("Import {}", transactions(ready)), ButtonVariant::Primary, cx)
                            .disabled(ready == 0)
                            .on_click(cx.listener(|this, _, _, cx| this.import(cx))),
                    ),
            )
    }

    /// "120 transactions · 112 ready · 6 duplicates · 2 need attention", and
    /// which rows the table shows when it is not all of them.
    fn summary(&self, preview: &CsvPreview, cx: &mut Context<Self>) -> gpui_kit::Div {
        let t = cx.palette().clone();
        let RowTotals { valid, duplicates, with_errors } = self.totals;
        let part = |text: String, color| div().text_color(color).child(text);
        let mut line = div()
            .flex()
            .flex_wrap()
            .gap(rems(0.75))
            .child(part(transactions(preview.total_rows), t.foreground))
            .child(part(format!("{} ready", valid - duplicates), t.success));
        if duplicates > 0 {
            line = line.child(part(format!("{duplicates} {}", if duplicates == 1 { "duplicate" } else { "duplicates" }), t.warning));
        }
        if with_errors > 0 {
            line = line.child(part(format!("{with_errors} need attention and will be skipped"), t.danger));
        }
        let shown = if preview.rows.len() < preview.total_rows {
            Some(dim(format!("Showing the first {} rows.", preview.rows.len()), cx))
        } else {
            None
        };
        div().flex().flex_col().gap(rems(0.25)).child(line).children(shown)
    }

    fn result_stage(&self, cx: &mut Context<Self>) -> gpui_kit::Div {
        let t = cx.palette().clone();
        let Some(result) = &self.result else {
            return div();
        };
        let stat = |value: usize, label: &str, color| {
            div().flex_1().flex().flex_col().items_center().child(div().text_size(rems(1.5)).text_color(color).child(value.to_string())).child(dim(label.to_string(), cx))
        };
        let headline = if let Some(r) = &self.restored {
            let mut parts = vec![transactions(r.transactions)];
            if !r.new_accounts.is_empty() {
                parts.push(plural(r.new_accounts.len(), "account"));
            }
            if r.new_categories > 0 {
                parts.push(categories(r.new_categories));
            }
            if r.new_subscriptions > 0 {
                parts.push(plural(r.new_subscriptions, "subscription"));
            }
            let words: Vec<&str> = parts.iter().map(String::as_str).collect();
            format!("Restored {}.", join_words(&words))
        } else if result.imported == 0 && !result.errors.is_empty() {
            "Nothing was imported.".to_string()
        } else if result.imported == 0 {
            "Nothing new to import.".to_string()
        } else {
            format!("Imported {}.", transactions(result.imported))
        };
        let mut body = div().flex().flex_col().gap(rems(0.75)).child(
            div().text_size(rems(0.875)).font_weight(gpui_kit::FontWeight::BOLD).text_color(t.bright).child(headline),
        ).child(
            div()
                .flex()
                .child(stat(result.imported, "Imported", t.success))
                .child(stat(result.skipped, "Skipped", t.secondary))
                .child(stat(result.errors.len(), "Errors", if result.errors.is_empty() { t.secondary } else { t.danger })),
        );
        if !result.errors.is_empty() {
            body = body.child(
                div()
                    .id("csv-errors")
                    .max_h(rems(10.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(rems(0.5))
                    .children(group_errors(&result.errors).into_iter().map(|(message, rows)| {
                        div()
                            .flex()
                            .flex_col()
                            .child(div().text_color(t.danger).child(message))
                            .children((!rows.is_empty()).then(|| dim(describe_rows(&rows), cx)))
                    })),
            );
        }
        body.child(
            div().flex().justify_end().gap(rems(0.5)).child(button("csv-done", "Done", ButtonVariant::Primary, cx).on_click(cx.listener(|_, _, _, cx| cx.emit(CsvImportEvent::Done)))),
        )
    }
}

impl Render for CsvImportDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.focus.ensure(window, cx);
        let error = self.error.clone().map(|e| alert(e, Status::Error, cx));
        let stage = match self.stage {
            Stage::Mapping => self.mapping_stage(window, cx),
            Stage::Preview => self.preview_stage(cx),
            Stage::Result => self.result_stage(cx),
        };
        let step = match self.stage {
            Stage::Mapping if self.backup.is_some() => "Step 1 of 2 · Review backup",
            Stage::Result if self.backup.is_some() => "Step 2 of 2 · Done",
            Stage::Mapping => "Step 1 of 3 · Match columns",
            Stage::Preview => "Step 2 of 3 · Review",
            Stage::Result => "Step 3 of 3 · Done",
        };
        let body = div().flex().flex_col().gap(rems(0.75)).child(dim(step, cx)).children(error).child(stage);
        modal_sized(
            52.,
            "Import Transactions",
            body,
            cx.listener(|_, _, _, cx| cx.emit(CsvImportEvent::Cancel)),
            cx,
        ).track_focus(&self.focus.handle)
            .on_action(cx.listener(|_, _: &super::ModalCancel, _, cx| cx.emit(CsvImportEvent::Cancel)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::test_support::{init, seeded_db};
    use gpui_kit::{TestAppContext, VisualTestContext};

    struct Env {
        dir: PathBuf,
    }

    impl Env {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!("chelete-csv-ui-{name}-{}", std::process::id()));
            std::fs::create_dir_all(&dir).unwrap();
            Self { dir }
        }
        fn csv(&self, name: &str, body: &str) -> String {
            let path = self.dir.join(name);
            std::fs::write(&path, body).unwrap();
            path.to_string_lossy().to_string()
        }
        fn mappings(&self) -> PathBuf {
            self.dir.join("mappings.json")
        }
    }

    impl Drop for Env {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).ok();
        }
    }

    fn setup<'a>(cx: &'a mut TestAppContext, env: &Env) -> (Entity<CsvImportDialog>, Arc<DbState>, &'a mut VisualTestContext) {
        init(cx);
        let db = seeded_db();
        let handle = db.clone();
        let accounts = commands::get_accounts(&db).unwrap();
        let categories = commands::get_categories(&db).unwrap();
        let path = env.mappings();
        let (dialog, vcx) = cx.add_window_view(move |window, cx| CsvImportDialog::new(db, accounts, categories, path, window, cx));
        (dialog, handle, vcx)
    }

    fn load(dialog: &Entity<CsvImportDialog>, path: &str, cx: &mut VisualTestContext) {
        let path = path.to_string();
        cx.update(|window, cx| dialog.update(cx, |d, cx| d.load_file(&path, window, cx)));
    }

    const BANK: &str = "Date,Payee,Debit,Credit,Account\n2026-03-01,Coffee,4.50,,Main\n2026-03-01,Coffee,4.50,,Main\n2026-03-02,Salary,,2000.00,Main\n";

    #[test]
    fn repeated_errors_are_grouped_by_message() {
        let errors: Vec<String> = (1..=7).map(|i| format!("Row {i}: no account selected.")).chain(["Row 9: Date is required.".to_string()]).collect();
        let groups = group_errors(&errors);
        assert_eq!(groups.len(), 2);
        assert_eq!(describe_rows(&groups[0].1), "7 rows: 1, 2, 3, 4, 5 and 2 more");
        assert_eq!(describe_rows(&groups[1].1), "Row 9");
    }

    #[gpui_kit::test]
    fn an_account_is_chosen_up_front_and_unknown_ones_are_caught_in_review(cx: &mut TestAppContext) {
        let env = Env::new("accounts");
        let (dialog, _db, cx) = setup(cx, &env);
        load(&dialog, &env.csv("a.csv", "Date,Description,Amount,Account\n2026-03-01,Coffee,-4.50,Nowhere\n"), cx);
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert!(d.mapping.default_account_id.is_some(), "the first account is chosen for you");
            assert!(d.is_ready());
        });
        // Clearing the default leaves a row whose account does not exist.
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(0), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.totals.with_errors, 1, "caught in review, not after importing");
            assert_eq!(d.ready_count(), 0);
            assert!(d.preview.as_ref().unwrap().rows[0].errors[0].contains("Nowhere"));
        });
    }

    #[gpui_kit::test]
    fn a_chelete_export_is_restored_as_a_backup(cx: &mut TestAppContext) {
        let env = Env::new("backup");
        let (dialog, db, cx) = setup(cx, &env);
        // An export from elsewhere: one account this database does not have.
        let mut data = commands::export_data(&db).unwrap();
        let moved = data.accounts[0].id.clone();
        data.accounts[0].name = "Travel Card".into();
        let count = data.transactions.iter().filter(|t| t.account_id == moved).count();
        assert!(count > 0);
        let path = env.csv("chelete-export.json", &serde_json::to_string(&data).unwrap());
        load(&dialog, &path, cx);
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            let (_, plan) = d.backup.as_ref().expect("recognised as a backup");
            assert_eq!(plan.new_accounts, ["Travel Card"]);
            assert_eq!(plan.transactions, count, "only the moved account's rows are new");
            assert!(d.column_choices.is_empty(), "no columns to match");
        });
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.restore(cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.stage(), Stage::Result);
            assert_eq!(d.result.as_ref().unwrap().imported, count);
        });
        let travel = commands::get_accounts(&db).unwrap().into_iter().find(|a| a.name == "Travel Card").unwrap();
        assert_eq!(commands::get_transactions(&db).unwrap().iter().filter(|t| t.account_id == travel.id).count(), count);
        // Loading it again finds nothing new.
        load(&dialog, &path, cx);
        cx.update(|_, cx| assert_eq!(dialog.read(cx).backup.as_ref().unwrap().1.transactions, 0));
    }

    /// A bank API export: transactions under "data", amounts nested with their currency.
    const BANK_JSON: &str = r#"{"account": "x", "data": [
        {"bookingDate": "2026-03-01", "remittanceInformation": "Coffee", "amount": {"value": "-4.50", "currency": "USD"}},
        {"bookingDate": "2026-03-02", "remittanceInformation": "Salary", "amount": {"value": "2000.00", "currency": "USD"}}
    ]}"#;

    #[gpui_kit::test]
    fn recognises_a_bank_json_file_and_imports_it(cx: &mut TestAppContext) {
        let env = Env::new("bank-json");
        let (dialog, db, cx) = setup(cx, &env);
        let before = commands::get_transactions(&db).unwrap().len();
        load(&dialog, &env.csv("bank.json", BANK_JSON), cx);
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            let file = d.file.as_ref().unwrap();
            assert_eq!((file.format, file.rows), (FileFormat::Json, 2));
            assert_eq!(d.samples[0], "2026-03-01", "each column shows an example value");
            assert_eq!(d.mapping.field_column(CsvField::Amount), Some("amount.value"), "nested amounts are recognised");
            assert!(missing_for_preview(&d.mapping).is_empty(), "the sign of the amount gives the type");
        });
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(1), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| assert_eq!(dialog.read(cx).ready_count(), 2));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.import(cx)));
        cx.update(|_, cx| {
            let result = dialog.read(cx).result.clone().unwrap();
            assert_eq!(result.imported, 2, "{:?}", result.errors);
        });
        let after = commands::get_transactions(&db).unwrap();
        assert_eq!(after.len(), before + 2);
        let kind = |d: &str| after.iter().find(|t| t.description == d).unwrap().transaction_type.clone();
        assert_eq!((kind("Coffee").as_str(), kind("Salary").as_str()), ("expense", "income"));
    }

    #[gpui_kit::test]
    fn counts_cover_the_whole_file_not_just_the_preview_rows(cx: &mut TestAppContext) {
        let env = Env::new("long");
        let (dialog, _db, cx) = setup(cx, &env);
        let mut body = String::from("Date,Description,Amount,Type\n");
        for day in 1..=28 {
            body.push_str(&format!("2026-02-{day:02},Bus,2.00,expense\n"));
        }
        body.push_str("2026-02-01,Bus,2.00,expense\nnot-a-date,Broken,1.00,expense\n");
        load(&dialog, &env.csv("long.csv", &body), cx);
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(1), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.preview.as_ref().unwrap().rows.len(), 20, "the table shows a sample");
            assert_eq!(d.totals, RowTotals { valid: 29, duplicates: 1, with_errors: 1 });
            assert_eq!(d.ready_count(), 28, "the button counts every row that will be imported");
        });
        cx.update(|_, cx| dialog.update(cx, |d, cx| { d.skip_duplicates = false; cx.notify() }));
        cx.update(|_, cx| assert_eq!(dialog.read(cx).ready_count(), 29));
    }

    #[gpui_kit::test]
    fn recognises_a_bank_csv_and_imports_it(cx: &mut TestAppContext) {
        let env = Env::new("bank");
        let (dialog, db, cx) = setup(cx, &env);
        let account = commands::get_accounts(&db).unwrap().remove(0);
        let before = commands::get_transactions(&db).unwrap().len();
        load(&dialog, &env.csv("bank.csv", BANK), cx);

        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert!(d.is_ready(), "Date/Payee/Debit/Credit are recognised without any clicks");
            assert_eq!(d.column_choices.len(), 5);
            assert_eq!(d.stage(), Stage::Mapping);
        });
        // The CSV names an account that does not exist, so fall back to a default.
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(1), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.stage(), Stage::Preview);
            assert_eq!(d.duplicates, vec![false, true, false]);
            assert_eq!(d.ready_count(), 2, "the repeated coffee is held back");
        });
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.import(cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.stage(), Stage::Result);
            let result = d.result.as_ref().unwrap();
            assert_eq!((result.imported, result.skipped), (2, 1));
            assert!(result.errors.is_empty(), "{:?}", result.errors);
        });
        let after = commands::get_transactions(&db).unwrap();
        assert_eq!(after.len(), before + 2);
        let salary = after.iter().find(|t| t.description == "Salary").expect("imported");
        assert_eq!((salary.amount, salary.transaction_type.as_str()), (200000, "income"));
        assert_eq!(salary.account_id, account.id);
    }

    #[gpui_kit::test]
    fn without_skipping_duplicates_both_coffees_import(cx: &mut TestAppContext) {
        let env = Env::new("nodedupe");
        let (dialog, db, cx) = setup(cx, &env);
        let before = commands::get_transactions(&db).unwrap().len();
        load(&dialog, &env.csv("bank.csv", BANK), cx);
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(1), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| { d.skip_duplicates = false; d.show_preview(cx); d.import(cx) }));
        assert_eq!(commands::get_transactions(&db).unwrap().len(), before + 3);
    }

    #[gpui_kit::test]
    fn assigning_a_field_releases_it_from_the_other_column(cx: &mut TestAppContext) {
        let env = Env::new("conflict");
        let (dialog, _db, cx) = setup(cx, &env);
        load(&dialog, &env.csv("bank.csv", BANK), cx);
        let payee = cx.update(|_, cx| dialog.read(cx).column_choices.iter().find(|(h, _)| h == "Payee").unwrap().1.clone());
        let date_index = field_options().iter().position(|(v, _)| v == "date").unwrap();
        cx.update(|window, cx| payee.update(cx, |c, cx| c.set_selected(Some(date_index), window, cx)));
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert_eq!(d.mapping.field_column(CsvField::Date), Some("Payee"));
            assert_eq!(d.mapping.columns.get("Date"), None, "old date column released");
            let released = d.column_choices.iter().find(|(h, _)| h == "Date").unwrap();
            assert_eq!(choice_value(&released.1, cx).as_deref(), Some(""), "its dropdown shows unmapped");
            assert!(!d.is_ready(), "description is now unmapped");
        });
    }

    #[gpui_kit::test]
    fn cannot_preview_until_the_mapping_is_complete(cx: &mut TestAppContext) {
        let env = Env::new("incomplete");
        let (dialog, _db, cx) = setup(cx, &env);
        load(&dialog, &env.csv("odd.csv", "foo,bar\n1,2\n"), cx);
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert!(!d.is_ready());
        });
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| assert_eq!(dialog.read(cx).stage(), Stage::Mapping));
    }

    #[gpui_kit::test]
    fn a_missing_file_shows_an_error_and_keeps_going(cx: &mut TestAppContext) {
        let env = Env::new("missing");
        let (dialog, _db, cx) = setup(cx, &env);
        load(&dialog, "/nonexistent/file.csv", cx);
        cx.update(|_, cx| {
            let d = dialog.read(cx);
            assert!(d.error.is_some());
            assert!(d.path.is_none());
            assert!(!d.is_ready());
        });
    }

    #[gpui_kit::test]
    fn rows_with_bad_data_are_reported_not_imported(cx: &mut TestAppContext) {
        let env = Env::new("baddata");
        let (dialog, db, cx) = setup(cx, &env);
        let before = commands::get_transactions(&db).unwrap().len();
        let csv = env.csv("bad.csv", "Date,Description,Amount,Type\n2026-03-01,Fine,10.00,expense\nnot-a-date,Broken,5.00,expense\n");
        load(&dialog, &csv, cx);
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(1), window, cx)));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        cx.update(|_, cx| assert_eq!(dialog.read(cx).ready_count(), 1));
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.import(cx)));
        assert_eq!(commands::get_transactions(&db).unwrap().len(), before + 1);
    }

    #[gpui_kit::test]
    fn the_mapping_is_remembered_for_the_same_layout(cx: &mut TestAppContext) {
        let env = Env::new("remember");
        let (dialog, db, cx) = setup(cx, &env);
        load(&dialog, &env.csv("bank.csv", BANK), cx);
        let acct = cx.update(|_, cx| dialog.read(cx).account.clone());
        cx.update(|window, cx| acct.update(cx, |c, cx| c.set_selected(Some(2), window, cx)));
        let chosen = cx.update(|_, cx| dialog.read(cx).mapping.default_account_id.clone());
        assert!(chosen.is_some());
        cx.update(|_, cx| dialog.update(cx, |d, cx| d.show_preview(cx)));
        assert!(env.mappings().exists(), "mapping written on preview");

        // A second dialog on a same-shaped file starts from the saved choices.
        let (db2, accounts, categories) = (db.clone(), commands::get_accounts(&db).unwrap(), commands::get_categories(&db).unwrap());
        let path = env.mappings();
        let second = cx.update(|window, cx| cx.new(|cx| CsvImportDialog::new(db2, accounts, categories, path, window, cx)));
        load(&second, &env.csv("bank-again.csv", BANK), cx);
        cx.update(|_, cx| {
            let d = second.read(cx);
            assert!(d.is_ready());
            assert!(d.mapping.default_account_id.is_some(), "default account restored from the saved mapping");
            assert_eq!(choice_value(&d.account, cx).as_deref(), d.mapping.default_account_id.as_deref());
        });
    }
}
