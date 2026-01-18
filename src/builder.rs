use crate::core::SupabaseClient;
use crate::error::{Result, SupaError};
use reqwest::Method;
use serde::Serialize;
use serde_json::Value;

/// A fluent query builder for constructing Supabase PostgREST queries.
#[derive(Debug, Clone)]
pub struct QueryBuilder {
    client: SupabaseClient,
    table: String,
    method: Method,
    params: Vec<(String, String)>,
    headers: Vec<(String, String)>,
    body: Option<Value>,
}

impl QueryBuilder {
    /// Create a new QueryBuilder for the specified table.
    pub fn new(client: SupabaseClient, table: &str) -> Self {
        Self {
            client,
            table: table.to_string(),
            method: Method::GET,
            params: Vec::new(),
            headers: Vec::new(),
            body: None,
        }
    }

    /// Execute the query and deserialize the result.
    pub async fn execute<T: serde::de::DeserializeOwned>(self) -> Result<T> {
        let client = self.client.clone();
        let value: Value = client.execute(self).await?;
        Ok(serde_json::from_value(value)?)
    }

    /// Execute a count query and return the count value.
    pub async fn execute_count(self) -> Result<i64> {
        let client = self.client.clone();
        let url = client
            .inner
            .url
            .join(&format!("rest/v1/{}", self.get_table()))?;

        let mut req = client
            .inner
            .http
            .head(url)
            .header("apikey", &client.inner.key)
            .header("Authorization", client.auth_header());

        for (k, v) in self.get_headers() {
            req = req.header(k, v);
        }
        req = req.query(self.get_params());

        let resp = req.send().await?;

        if !resp.status().is_success() {
            return Err(SupaError::ApiError {
                code: resp.status().as_u16(),
                message: format!("Count failed: {}", resp.status()),
                details: None,
            });
        }

        let range = resp
            .headers()
            .get("content-range")
            .and_then(|v| v.to_str().ok())
            .unwrap_or("*/0");

        let count = range
            .split('/')
            .next_back()
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);

        Ok(count)
    }

    pub fn get_table(&self) -> &str {
        &self.table
    }

    pub fn get_method(&self) -> &Method {
        &self.method
    }

    pub fn get_params(&self) -> &Vec<(String, String)> {
        &self.params
    }

    pub fn get_headers(&self) -> &Vec<(String, String)> {
        &self.headers
    }

    pub fn get_body(&self) -> &Option<Value> {
        &self.body
    }

    // ==================== Modifiers ====================

    /// Select specific columns to return.
    pub fn select(mut self, columns: &str) -> Self {
        self.method = Method::GET;
        self.params
            .push(("select".to_string(), columns.to_string()));
        self
    }

    /// Insert one or more rows into the table.
    pub fn insert<T: Serialize>(mut self, body: T) -> Self {
        self.method = Method::POST;
        self.headers
            .push(("Prefer".to_string(), "return=representation".to_string()));
        self.body = Some(serde_json::to_value(body).unwrap());
        self
    }

    /// Update rows matching the filters.
    pub fn update<T: Serialize>(mut self, body: T) -> Self {
        self.method = Method::PATCH;
        self.headers
            .push(("Prefer".to_string(), "return=representation".to_string()));
        self.body = Some(serde_json::to_value(body).unwrap());
        self
    }

    /// Delete rows matching the filters.
    pub fn delete(mut self) -> Self {
        self.method = Method::DELETE;
        self.headers
            .push(("Prefer".to_string(), "return=representation".to_string()));
        self
    }

    /// Upsert (insert or update on conflict).
    pub fn upsert<T: Serialize>(mut self, body: T, on_conflict: &str) -> Self {
        self.method = Method::POST;
        self.headers.push((
            "Prefer".to_string(),
            "resolution=merge-duplicates,return=representation".to_string(),
        ));
        self.params
            .push(("on_conflict".to_string(), on_conflict.to_string()));
        self.body = Some(serde_json::to_value(body).unwrap());
        self
    }

    /// Insert only if no conflict exists.
    pub fn insert_if_unique<T: Serialize>(mut self, body: T, unique_column: &str) -> Self {
        self.method = Method::POST;
        self.headers.push((
            "Prefer".to_string(),
            "resolution=ignore-duplicates,return=representation".to_string(),
        ));
        self.params
            .push(("on_conflict".to_string(), unique_column.to_string()));
        self.body = Some(serde_json::to_value(body).unwrap());
        self
    }

    /// Order the results by a column.
    pub fn order(mut self, column: &str, ascending: bool) -> Self {
        let direction = if ascending { "asc" } else { "desc" };
        self.params
            .push(("order".to_string(), format!("{}.{}", column, direction)));
        self
    }

    /// Limit the number of rows returned.
    pub fn limit(mut self, count: usize) -> Self {
        // Some PostgREST versions use Range-Unit, but limit param is standard.
        // self.headers.push(("Range-Unit".to_string(), "items".to_string()));
        self.params.push(("limit".to_string(), count.to_string()));
        self
    }

    /// Offset the rows returned.
    pub fn offset(mut self, count: usize) -> Self {
        self.params.push(("offset".to_string(), count.to_string()));
        self
    }

    /// Return a single object instead of an array.
    pub fn single(mut self) -> Self {
        self.headers.push((
            "Accept".to_string(),
            "application/vnd.pgrst.object+json".to_string(),
        ));
        self
    }

    /// Get the count of rows matching the query.
    pub fn count(mut self, count_type: &str) -> Self {
        self.method = Method::HEAD;
        self.headers
            .push(("Prefer".to_string(), format!("count={}", count_type)));
        self
    }

    // ==================== Filters ====================

    /// Match a specific value (Quality).
    pub fn eq(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("eq.{}", value.to_string())));
        self
    }

    /// Match a value greater than.
    pub fn gt(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("gt.{}", value.to_string())));
        self
    }

    /// Match a value greater than or equal.
    pub fn gte(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("gte.{}", value.to_string())));
        self
    }

    /// Match a value less than.
    pub fn lt(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("lt.{}", value.to_string())));
        self
    }

    /// Match a value less than or equal.
    pub fn lte(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("lte.{}", value.to_string())));
        self
    }

    /// Match a value not equal.
    pub fn neq(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("neq.{}", value.to_string())));
        self
    }

    /// Match string pattern (case-sensitive).
    pub fn like(mut self, column: &str, pattern: &str) -> Self {
        self.params
            .push((column.to_string(), format!("like.{}", pattern)));
        self
    }

    /// Match string pattern (case-insensitive).
    pub fn ilike(mut self, column: &str, pattern: &str) -> Self {
        self.params
            .push((column.to_string(), format!("ilike.{}", pattern)));
        self
    }

    /// Array contains all values.
    pub fn contains<T: ToString>(mut self, column: &str, values: &[T]) -> Self {
        let vals: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.params
            .push((column.to_string(), format!("cs.{{{}}}", vals.join(","))));
        self
    }

    /// Array contained by values.
    pub fn contained_by<T: ToString>(mut self, column: &str, values: &[T]) -> Self {
        let vals: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.params
            .push((column.to_string(), format!("cd.{{{}}}", vals.join(","))));
        self
    }

    /// Array overlaps values.
    pub fn overlaps<T: ToString>(mut self, column: &str, values: &[T]) -> Self {
        let vals: Vec<String> = values.iter().map(|v| v.to_string()).collect();
        self.params
            .push((column.to_string(), format!("ov.{{{}}}", vals.join(","))));
        self
    }

    /// Range contains value.
    pub fn range_contains(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("cs.{}", value.to_string())));
        self
    }

    /// Range/Array is adjacent to.
    pub fn adjacent(mut self, column: &str, value: impl ToString) -> Self {
        self.params
            .push((column.to_string(), format!("adj.{}", value.to_string())));
        self
    }

    /// Match values in a list.
    pub fn in_<T: ToString>(mut self, column: &str, values: &[T]) -> Self {
        let val_str = values
            .iter()
            .map(|v| v.to_string())
            .collect::<Vec<String>>()
            .join(",");
        self.params
            .push((column.to_string(), format!("in.({})", val_str)));
        self
    }

    /// Use the specialized 'is' operator for null/true/false.
    pub fn is(mut self, column: &str, value: &str) -> Self {
        self.params
            .push((column.to_string(), format!("is.{}", value)));
        self
    }

    /// Full text search.
    pub fn text_search(mut self, column: &str, query: &str, config: Option<&str>) -> Self {
        let val = match config {
            Some(cfg) => format!("fts.{}({})", cfg, query),
            None => format!("fts.{}", query),
        };
        self.params.push((column.to_string(), val));
        self
    }

    pub fn plfts(mut self, column: &str, query: &str, config: Option<&str>) -> Self {
        let val = match config {
            Some(cfg) => format!("plfts.{}({})", cfg, query),
            None => format!("plfts.{}", query),
        };
        self.params.push((column.to_string(), val));
        self
    }

    pub fn phfts(mut self, column: &str, query: &str, config: Option<&str>) -> Self {
        let val = match config {
            Some(cfg) => format!("phfts.{}({})", cfg, query),
            None => format!("phfts.{}", query),
        };
        self.params.push((column.to_string(), val));
        self
    }

    pub fn wfts(mut self, column: &str, query: &str, config: Option<&str>) -> Self {
        let val = match config {
            Some(cfg) => format!("wfts.{}({})", cfg, query),
            None => format!("wfts.{}", query),
        };
        self.params.push((column.to_string(), val));
        self
    }

    /// Negate a filter.
    pub fn not(mut self, column: &str, operator: &str, value: impl ToString) -> Self {
        self.params.push((
            column.to_string(),
            format!("not.{}.{}", operator, value.to_string()),
        ));
        self
    }

    /// OR filter.
    pub fn or(mut self, filters: &str) -> Self {
        self.params
            .push(("or".to_string(), format!("({})", filters)));
        self
    }

    /// AND filter.
    pub fn and(mut self, filters: &str) -> Self {
        self.params
            .push(("and".to_string(), format!("({})", filters)));
        self
    }

    /// Raw filter (col, operator, value).
    pub fn filter(mut self, column: &str, operator: &str, value: impl ToString) -> Self {
        self.params.push((
            column.to_string(),
            format!("{}.{}", operator, value.to_string()),
        ));
        self
    }

    /// Match multiple columns with equality.
    pub fn match_<V: ToString>(mut self, criteria: &std::collections::HashMap<&str, V>) -> Self {
        for (k, v) in criteria {
            self = self.eq(k, v.to_string());
        }
        self
    }
}
