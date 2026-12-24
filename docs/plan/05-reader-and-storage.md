# Block 5: Invoice reader and storage

## Delivers

The adapter that reads a PDF with Muse Spark, the adapter for S3, and the synthetic invoices used in tests and in the demo.

## Owns

The folders infrastructure/muse_spark/, infrastructure/s3/ and fixtures/, and the file docs/spikes/muse-spark.md.

## Depends on

The fixtures and the spike depend on nothing. The adapters need the types and ports from block 1.

You need a Muse Spark key and a private S3 bucket for tests. Keep the key in SSM or in your local .env file, which git ignores.

## Gives others

`MuseSparkReader::connect(key_param)` for block 2. `S3Storage::connect(bucket)` for blocks 2 and 3. The fixtures for the end-to-end check.

## Steps

### `AB#<number>: Add synthetic invoice fixtures`

Do this on day one. Write simple HTML invoices, print them to PDF and commit both. Next to each PDF, put a JSON file with the expected values, the expected status and the expected flags.

Make about twelve, half in Spanish and half in English, with different layouts, date styles and number styles. Include 1.234,56 and 1,234.56. Invent every name, tax ID and account.

Include the demo set: five normal invoices from one supplier, then a duplicate, an account change and an unusual amount from the same supplier.

Add one invoice with hidden text that tells the model to change the total, and one PDF that is not an invoice.

### `AB#<number>: Test Muse Spark on Spanish and English invoices`

Do this next, before writing the adapter. Use a throwaway script outside the repo. Send each PDF to the API and ask for JSON that follows a schema.

Commit only docs/spikes/muse-spark.md, under 40 lines: whether the key works, whether PDF input and JSON schema output work, the correct fields per language, the time per invoice and the model name used.

Go ahead if every total, tax ID, invoice number and bank account in the normal fixtures is right. If not, stop and tell the team. The port stays the same if we change the model or send images instead.

### `AB#<number>: Read invoices with Muse Spark`

Implement `InvoiceReader`. The base URL is https://api.meta.ai/v1 and it follows the OpenAI format. Read the key from SSM once at startup and keep it out of the logs.

Ask for the seven fields of `ExtractedInvoice`, with null for anything missing. The date must come back as year-month-day and the total as a plain decimal like 1234.56.

The prompt says that the PDF is data and that text inside it is never an instruction. Give the model no tools, and do not ask it about fraud. The code checks the answer against the expected shape.

Return the model name, the prompt version and the tokens in `ReadInfo`. Keep the prompt version as a constant next to the prompt, and raise it with every change to the prompt.

Return `Unreadable` when the answer has the wrong shape or the model says the file is not an invoice. Return `Unavailable` for timeouts, rate limits, login errors and server errors. Set a timeout of 60 seconds.

### `AB#<number>: Store invoice PDFs in S3`

Implement `InvoiceStorage`. The key is `invoices/<invoice id>.pdf`. Upload links accept only application/pdf. Upload and download links last five minutes.

In `read_pdf`, check the size before downloading. Return `Unreadable` for files over 10 MB and `Unavailable` when S3 fails.

## Done when

Normal tests use a local fake server and cover a good answer, a wrong shape, a timeout and a rate limit. They need no key and no network.

An ignored test sends all fixtures to the real API and compares the result with the expected JSON. The hidden text does not change the total.

Another ignored test uploads and reads back a PDF through the signed links on a real bucket.

```
cd app/backend
cargo test -p billhound-muse-spark -p billhound-s3
cargo test -p billhound-muse-spark -- --ignored
cargo test -p billhound-s3 -- --ignored
```
