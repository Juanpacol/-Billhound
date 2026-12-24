# Design decisions

This page explains the main choices in Billhound, what we gave up and what we left out. Update it when a choice changes.

## Invoices are processed through a queue

Reading a PDF with a model is slow and can fail. With a queue, the upload finishes at once and a failed invoice is tried again. The cost is that the result is not immediate, so the web app must show invoices that are still waiting.

## Repeated messages are safe

SQS can deliver the same message twice. The worker only processes `Pending` invoices, so a second message changes nothing. A version number on each supplier stops two copies that arrive together from missing each other.

## Fraud rules are plain code

The model only reads the invoice. The rules are code, so they give the same answer every time and can be tested. They catch fewer cases than a model might, but every flag has a clear reason and hidden text in an invoice cannot change them.

## A person decides

No invoice is approved or rejected without an analyst. This is slower than automatic approval, but a wrong payment costs more than a short review.

## Every result can be explained

Each analysis keeps the model name, the prompt version and the rule limits. Corrections keep the value the model read. This needs a little more storage, and in return we can explain an old flag after the prompt or the limits change.

## Lambda instead of servers

Lambda costs nothing while idle and AWS manages the machines. The first call after a quiet period is slower, which is fine for a demo.

## Aurora DSQL for the data

We need transactions and relations between invoices and suppliers. DSQL is relational, has a free tier and costs little when idle. It is not exactly PostgreSQL and has no blocking locks, so we test every migration and query on a real cluster.

## Hexagonal architecture

The rules do not know about AWS, SQL or the model. We can replace Muse Spark or test without AWS by changing one adapter. The cost is more files and some code to convert between layers.

## What we left out

Microservices, Kubernetes, Kafka, Redis and several regions solve problems of scale that this project does not have. They would add cost and maintenance.

AI agents are not needed, because the steps are always the same. Search over supplier contracts could be a second phase, after the main flow works.
