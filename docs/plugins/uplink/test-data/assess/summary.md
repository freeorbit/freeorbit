# Assess: the size of the job

GM-02, low risk. D27 unless a row says D28.

## Checks

| Check | Stories | Rules |
| --- | --- | --- |
| `gmail-assess-summary` shows the manifest's message count and mailbox bytes, Spam, Trash, and Drafts included, 60 contacts, 2 calendars, and the service estimate | GM-02 | R-38 |
| `tiny`, `typical`, and `large` match their manifests too | GM-02 | R-38 |
| `gmail-assess-empty` shows a zero for every count and an estimate of 0, and still offers continue and stop | GM-02 | |
| `gmail-assess-ines` shows 0 contacts and 0 calendars | GM-02 | |
| The summary says it is a snapshot that leaves out mail after the export; the estimate is labeled an estimate | GM-02 | |
| The help says the counts are a snapshot and the service count is an estimate | GM-02 | |
| Stop without forget keeps the path and summary; stop with forget is `gmail-assess-forgotten` | GM-02 | R-94, R-96 |
| Continue opens Choose a provider with nothing copied | GM-02 | |
| No summary line shows a domain, an address, a subject, or a canary | GM-02 | R-21 |
| D28 `small` over IMAP gives the same mail count and estimate as D27 `small` | GM-02, GM-26 | R-97 |
| All of the above with AI off and no model | GM-02 | R-27 |
