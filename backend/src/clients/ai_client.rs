use serde::{Deserialize, Serialize};

use crate::error::{AppError, AppResult};

#[derive(Debug, Serialize)]
struct ChatRequest {
    model: String,
    messages: Vec<ChatMessage>,
    temperature: f32,
}

#[derive(Debug, Serialize, Deserialize)]
struct ChatMessage {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct ChatResponse {
    choices: Vec<ChatChoice>,
}

#[derive(Debug, Deserialize)]
struct ChatChoice {
    message: ChatMessage,
}

#[derive(Debug, Deserialize)]
pub struct IssueEnrichment {
    pub summary: String,
    pub impact: String,
    pub fix: String,
    pub task: String,
    pub cursor_prompt: String,
    pub acceptance_criteria: String,
}

pub struct AiClient {
    api_key: Option<String>,
    base_url: String,
    model: String,
    http: reqwest::Client,
}

impl AiClient {
    pub fn new(api_key: Option<String>, base_url: &str, model: &str) -> Self {
        Self {
            api_key,
            base_url: base_url.trim_end_matches('/').to_string(),
            model: model.to_string(),
            http: reqwest::Client::new(),
        }
    }

    pub async fn enrich_issue(
        &self,
        rule_id: &str,
        raw_message: &str,
        selector: Option<&str>,
        html_snippet: Option<&str>,
        page_url: &str,
        wcag_refs: &[String],
    ) -> AppResult<IssueEnrichment> {
        if self.api_key.is_none() {
            return Ok(fallback_enrichment(rule_id, raw_message, selector, page_url, wcag_refs));
        }

        let prompt = format!(
            r#"You are an accessibility expert helping developers fix WCAG issues.

Given this automated scan finding, produce a JSON object with these fields:
- summary: plain-language problem description (2-3 sentences)
- impact: why it matters for users with disabilities
- fix: suggested fix with code example if applicable
- task: a developer task title and description
- cursor_prompt: a complete Cursor/AI coding prompt to fix this issue
- acceptance_criteria: bullet points for when the fix is done

IMPORTANT: Base your response ONLY on the provided finding. Do not invent additional issues.

Finding:
- Rule: {rule_id}
- WCAG: {wcag}
- Page: {page_url}
- Selector: {selector}
- HTML: {html}
- Message: {raw_message}

Respond with ONLY valid JSON, no markdown."#,
            rule_id = rule_id,
            wcag = wcag_refs.join(", "),
            page_url = page_url,
            selector = selector.unwrap_or("unknown"),
            html = html_snippet.unwrap_or("N/A"),
            raw_message = raw_message,
        );

        match self.chat(&prompt).await {
            Ok(content) => parse_enrichment(&content).or_else(|_| {
                Ok(fallback_enrichment(rule_id, raw_message, selector, page_url, wcag_refs))
            }),
            Err(_) => Ok(fallback_enrichment(
                rule_id,
                raw_message,
                selector,
                page_url,
                wcag_refs,
            )),
        }
    }

    pub async fn generate_executive_summary(
        &self,
        url: &str,
        score: i32,
        issue_count: i64,
        critical: i64,
        serious: i64,
    ) -> AppResult<String> {
        if self.api_key.is_none() {
            return Ok(fallback_executive_summary(url, score, issue_count, critical, serious));
        }

        let prompt = format!(
            r#"Write a 2-3 paragraph executive summary for an accessibility report.
URL: {url}
Score: {score}/100 (heuristic, not legal certification)
Total issues: {issue_count}
Critical: {critical}, Serious: {serious}

Explain what was scanned, key findings, and recommended next steps.
Mention this is automated + AI-assisted, not a full manual audit.
Write in professional but accessible language."#
        );

        match self.chat(&prompt).await {
            Ok(content) => Ok(content),
            Err(_) => Ok(fallback_executive_summary(url, score, issue_count, critical, serious)),
        }
    }

    async fn chat(&self, prompt: &str) -> AppResult<String> {
        let api_key = self
            .api_key
            .as_ref()
            .ok_or_else(|| AppError::Internal("No API key".into()))?;

        let request = ChatRequest {
            model: self.model.clone(),
            messages: vec![
                ChatMessage {
                    role: "system".into(),
                    content: "You are an accessibility expert. Respond with JSON when asked.".into(),
                },
                ChatMessage {
                    role: "user".into(),
                    content: prompt.into(),
                },
            ],
            temperature: 0.3,
        };

        let response = self
            .http
            .post(format!("{}/chat/completions", self.base_url))
            .header("Authorization", format!("Bearer {api_key}"))
            .json(&request)
            .send()
            .await
            .map_err(|e| AppError::External(format!("AI API error: {e}")))?;

        if !response.status().is_success() {
            let body = response.text().await.unwrap_or_default();
            return Err(AppError::External(format!("AI API error: {body}")));
        }

        let chat: ChatResponse = response
            .json()
            .await
            .map_err(|e| AppError::External(format!("AI parse error: {e}")))?;

        chat.choices
            .first()
            .map(|c| c.message.content.clone())
            .ok_or_else(|| AppError::External("Empty AI response".into()))
    }
}

fn parse_enrichment(content: &str) -> AppResult<IssueEnrichment> {
    let cleaned = content
        .trim()
        .trim_start_matches("```json")
        .trim_start_matches("```")
        .trim_end_matches("```")
        .trim();

    serde_json::from_str(cleaned).map_err(|e| AppError::External(format!("JSON parse error: {e}")))
}

fn fallback_enrichment(
    rule_id: &str,
    raw_message: &str,
    selector: Option<&str>,
    page_url: &str,
    wcag_refs: &[String],
) -> IssueEnrichment {
    let selector = selector.unwrap_or("the affected element");
    IssueEnrichment {
        summary: format!(
            "An accessibility issue was detected ({rule_id}): {raw_message}"
        ),
        impact: "This issue may affect users who rely on assistive technologies such as screen readers or keyboard navigation.".into(),
        fix: format!(
            "Review the element at `{selector}` and apply the appropriate fix according to WCAG guidelines ({wcag}).",
            wcag = wcag_refs.join(", ")
        ),
        task: format!("Fix {rule_id} on {page_url} — {raw_message}"),
        cursor_prompt: format!(
            "You are fixing WCAG 2.2 AA accessibility issues in a web application.\n\n\
             Issue:\n{raw_message}\n\n\
             Live page:\n{page_url}\n\n\
             Affected selector:\n{selector}\n\n\
             Required fix:\nFix the {rule_id} violation. Refer to WCAG: {wcag}.\n\n\
             Acceptance criteria:\n\
             - The element meets WCAG requirements.\n\
             - Keyboard users can interact with the element.\n\
             - axe-core no longer reports this issue.",
            wcag = wcag_refs.join(", ")
        ),
        acceptance_criteria: "- Element meets WCAG requirements\n- Keyboard accessible\n- axe-core no longer reports this issue".into(),
    }
}

fn fallback_executive_summary(
    url: &str,
    score: i32,
    issue_count: i64,
    critical: i64,
    serious: i64,
) -> String {
    format!(
        "This report presents the results of an automated accessibility scan of {url}. \
         The site received a heuristic accessibility score of {score}/100 based on detected issues.\n\n\
         A total of {issue_count} issues were found, including {critical} critical and {serious} serious violations. \
         Critical and serious issues should be prioritized as they most significantly impact users with disabilities.\n\n\
         This is an automated and AI-assisted technical review, not a full manual accessibility audit or legal compliance certification. \
         Some issues require manual testing with keyboard navigation and screen readers."
    )
}
