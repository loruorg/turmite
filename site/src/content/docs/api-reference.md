---
title: API reference
seoTitle: Crypto payment API reference
description: Every merchant endpoint, request field, response and webhook payload, generated from openapi.yaml.
---

This page is generated from [`openapi.yaml`](https://github.com/turmitehq/turmite/blob/main/openapi.yaml) in the repository. The file is an OpenAPI 3.1 document, also at [/openapi.yaml](/openapi.yaml) and [/openapi.json](/openapi.json). Load it into your own tools to generate a client or to test requests.

The base URL is your site URL, for example `https://pay.example.com`. Send the project API key in the `x-api-key` header. Payout endpoints also need a JWT from `POST /v1/auth` in the `Authorization: Bearer` header. Every error has the [same JSON format](/docs/errors/). For the steps with examples, see [Create payments and invoices](/docs/create-payments/), [Webhooks](/docs/webhooks/) and [Payouts with the API](/docs/payouts-api/).
