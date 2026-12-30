---
title: Verify webhooks
seoTitle: Verify webhook HMAC signatures in six languages
description: Check the signature of a webhook in Node.js, PHP, Python, Go, Ruby or Rust before your shop uses the body.
sidebarTitle: Verify webhooks
---

Check the signature of each webhook before you read the body. Every delivery has two signatures, made with the same secret. Check one of them:

| Your code | Check | Why |
|---|---|---|
| New | `x-turmite-signature` | It covers a timestamp, so you can refuse a replay |
| Exists for the common hosted-gateway API | `x-turmite-sig` | Your check works as it is. You can set the [header name](/docs/webhooks/#headers) that your code reads |

The examples use the IPN secret in `TM_IPN_SECRET`. For a project endpoint, use the secret of that endpoint. See [The secrets](/docs/webhooks/#the-secrets).

In TypeScript, the [SDK](/docs/sdk/#verify-webhooks) has a function for each signature.

## Verify the timestamp signature

1. Read the raw body bytes before you parse JSON.
2. Read `x-turmite-timestamp`. Refuse the request if it is more than 5 minutes from your clock.
3. Calculate HMAC-SHA256 with the secret over the timestamp, a full stop and the raw body.
4. Encode the result as lowercase hex and add `v1=` before it.
5. Compare the result with `x-turmite-signature` in constant time.

### Node.js

```js
import crypto from 'node:crypto';
import express from 'express';

const secret = process.env.TM_IPN_SECRET;

function verifyV1(rawBody, headers) {
  const ts = String(headers['x-turmite-timestamp'] ?? '');
  const sig = String(headers['x-turmite-signature'] ?? '');
  if (!Buffer.isBuffer(rawBody)) return false;
  if (!/^\d+$/.test(ts) || Math.abs(Date.now() / 1000 - Number(ts)) > 300) return false;
  const mac = crypto.createHmac('sha256', secret).update(`${ts}.`).update(rawBody).digest('hex');
  const want = Buffer.from(`v1=${mac}`);
  const got = Buffer.from(sig);
  return want.length === got.length && crypto.timingSafeEqual(want, got);
}

const app = express();
app.post('/turmite/webhook', express.raw({ type: 'application/json' }), (req, res) => {
  if (!verifyV1(req.body, req.headers)) return res.sendStatus(401);
  const event = JSON.parse(req.body.toString('utf8'));
  // Update the order here. Make this step idempotent.
  res.sendStatus(200);
});
app.listen(3000);
```

### PHP

```php
<?php
$secret = getenv('TM_IPN_SECRET');
$raw = file_get_contents('php://input');
$ts = $_SERVER['HTTP_X_TURMITE_TIMESTAMP'] ?? '';
$sig = $_SERVER['HTTP_X_TURMITE_SIGNATURE'] ?? '';

$want = 'v1=' . hash_hmac('sha256', $ts . '.' . $raw, $secret);
if (!ctype_digit($ts) || abs(time() - (int) $ts) > 300 || !hash_equals($want, $sig)) {
    http_response_code(401);
    exit;
}

$event = json_decode($raw, true);
// Update the order here. Make this step idempotent.
http_response_code(200);
```

### Python

```python
import hashlib
import hmac
import os
import time

from flask import Flask, abort, request

app = Flask(__name__)
SECRET = os.environ["TM_IPN_SECRET"].encode()


def verify_v1(raw: bytes, headers) -> bool:
    ts = headers.get("x-turmite-timestamp", "")
    sig = headers.get("x-turmite-signature", "")
    if not ts.isdigit() or abs(time.time() - int(ts)) > 300:
        return False
    mac = hmac.new(SECRET, ts.encode() + b"." + raw, hashlib.sha256).hexdigest()
    return hmac.compare_digest("v1=" + mac, sig)


@app.post("/turmite/webhook")
def webhook():
    raw = request.get_data()
    if not verify_v1(raw, request.headers):
        abort(401)
    event = request.get_json()
    # Update the order here. Make this step idempotent.
    return "", 200
```

### Go

```go
package main

import (
	"crypto/hmac"
	"crypto/sha256"
	"encoding/hex"
	"io"
	"net/http"
	"os"
	"strconv"
	"time"
)

var secret = []byte(os.Getenv("TM_IPN_SECRET"))

func verifyV1(h http.Header, body []byte) bool {
	ts := h.Get("X-Turmite-Timestamp")
	n, err := strconv.ParseInt(ts, 10, 64)
	if err != nil {
		return false
	}
	if d := time.Now().Unix() - n; d > 300 || d < -300 {
		return false
	}
	mac := hmac.New(sha256.New, secret)
	mac.Write([]byte(ts + "."))
	mac.Write(body)
	want := "v1=" + hex.EncodeToString(mac.Sum(nil))
	return hmac.Equal([]byte(want), []byte(h.Get("X-Turmite-Signature")))
}

func webhook(w http.ResponseWriter, r *http.Request) {
	body, err := io.ReadAll(io.LimitReader(r.Body, 1<<20))
	if err != nil || !verifyV1(r.Header, body) {
		w.WriteHeader(http.StatusUnauthorized)
		return
	}
	// Parse body and update the order here. Make this step idempotent.
	w.WriteHeader(http.StatusOK)
}

func main() {
	http.HandleFunc("POST /turmite/webhook", webhook)
	http.ListenAndServe(":3000", nil)
}
```

### Ruby

```ruby
require "json"
require "openssl"
require "sinatra"

SECRET = ENV.fetch("TM_IPN_SECRET")

def verify_v1(raw, ts, sig)
  return false unless ts.to_s.match?(/\A\d+\z/)
  return false if (Time.now.to_i - ts.to_i).abs > 300

  want = "v1=" + OpenSSL::HMAC.hexdigest("SHA256", SECRET, "#{ts}.#{raw}")
  OpenSSL.secure_compare(want, sig.to_s)
end

post "/turmite/webhook" do
  raw = request.body.read
  ts = request.env["HTTP_X_TURMITE_TIMESTAMP"]
  sig = request.env["HTTP_X_TURMITE_SIGNATURE"]
  halt 401 unless verify_v1(raw, ts, sig)

  event = JSON.parse(raw)
  # Update the order here. Make this step idempotent.
  status 200
end
```

### Rust

With the crates `axum`, `hex`, `hmac` 0.13, `serde_json`, `sha2` 0.11 and `tokio`:

```rust
use std::time::{SystemTime, UNIX_EPOCH};

use axum::{Router, body::Bytes, http::{HeaderMap, StatusCode}, routing::post};
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

fn verify_v1(secret: &[u8], headers: &HeaderMap, body: &[u8]) -> bool {
    let header = |name: &str| headers.get(name).and_then(|v| v.to_str().ok()).unwrap_or("");
    let ts = header("x-turmite-timestamp");
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    if !ts.parse::<u64>().is_ok_and(|t| t.abs_diff(now) <= 300) {
        return false;
    }
    let Some(Ok(signature)) = header("x-turmite-signature").strip_prefix("v1=").map(hex::decode) else {
        return false;
    };
    let mut mac = Hmac::<Sha256>::new_from_slice(secret).expect("HMAC takes a key of any size");
    mac.update(ts.as_bytes());
    mac.update(b".");
    mac.update(body);
    mac.verify_slice(&signature).is_ok()
}

async fn webhook(headers: HeaderMap, body: Bytes) -> StatusCode {
    let secret = std::env::var("TM_IPN_SECRET").expect("TM_IPN_SECRET is not set");
    if !verify_v1(secret.as_bytes(), &headers, &body) {
        return StatusCode::UNAUTHORIZED;
    }
    let Ok(event) = serde_json::from_slice::<serde_json::Value>(&body) else {
        return StatusCode::BAD_REQUEST;
    };
    if event["payment_status"] == "finished" {
        // Update the order event["order_id"] here. Make this step idempotent.
    }
    StatusCode::OK
}

#[tokio::main]
async fn main() {
    let app = Router::new().route("/turmite/webhook", post(webhook));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}
```

## Verify the compatible signature

This is the signature of the common hosted-gateway API. The body of each delivery is the key-sorted JSON.

1. Make the key-sorted JSON from the raw body:
   - Sort the members of each object by key. Compare keys as UTF-8 bytes. Keep the order of arrays.
   - Write compact JSON with no whitespace.
   - Copy each number exactly as it is in the raw body.
   - In strings, escape only `"`, `\` and control characters. Do not escape `/` or non-ASCII characters.
2. Calculate HMAC-SHA512 with the secret over that text.
3. Encode the result as lowercase hex.
4. Compare the result with the signature header in constant time.

The examples read the default header `x-turmite-sig`. If you changed **IPN signature header** in **Settings**, read that name.

### Node.js

```js
import { verifyIpnSignature } from '@turmite/sdk';

// In an Express route with express.raw({ type: 'application/json' }):
const ok = await verifyIpnSignature(req.body, req.headers['x-turmite-sig'], process.env.TM_IPN_SECRET);
if (!ok) return res.sendStatus(401);
const payment = JSON.parse(req.body.toString('utf8'));
```

### PHP

```php
<?php
function tm_sort_keys($value) {
    if (is_array($value)) {
        if (!array_is_list($value)) {
            ksort($value, SORT_STRING);
        }
        foreach ($value as $key => $item) {
            $value[$key] = tm_sort_keys($item);
        }
    }
    return $value;
}

$secret = getenv('TM_IPN_SECRET');
$raw = file_get_contents('php://input');
$sig = strtolower($_SERVER['HTTP_X_TURMITE_SIG'] ?? '');
$data = json_decode($raw, true);

$canonical = json_encode(tm_sort_keys($data), JSON_UNESCAPED_SLASHES | JSON_UNESCAPED_UNICODE);
$want = hash_hmac('sha512', $canonical, $secret);
if (!is_array($data) || !hash_equals($want, $sig)) {
    http_response_code(401);
    exit;
}
// $data is the payment object. Update the order here.
http_response_code(200);
```

`array_is_list` needs PHP 8.1 or later.

### Python

```python
import hashlib
import hmac
import json


def verify_compat(raw: bytes, signature: str, ipn_secret: bytes) -> bool:
    canonical = json.dumps(
        json.loads(raw), sort_keys=True, separators=(",", ":"), ensure_ascii=False
    )
    want = hmac.new(ipn_secret, canonical.encode(), hashlib.sha512).hexdigest()
    return hmac.compare_digest(want, (signature or "").lower())


# Flask: verify_compat(request.get_data(), request.headers.get("x-turmite-sig"), SECRET)
```

### Go

```go
package webhook

import (
	"bytes"
	"crypto/hmac"
	"crypto/sha512"
	"encoding/hex"
	"encoding/json"
	"strings"
)

// Go encodes map keys in sorted order. UseNumber keeps each number as it was sent.
func VerifyCompat(body []byte, signature string, ipnSecret []byte) bool {
	dec := json.NewDecoder(bytes.NewReader(body))
	dec.UseNumber()
	var v any
	if err := dec.Decode(&v); err != nil {
		return false
	}
	var buf bytes.Buffer
	enc := json.NewEncoder(&buf)
	enc.SetEscapeHTML(false)
	if err := enc.Encode(v); err != nil {
		return false
	}
	canonical := bytes.TrimSuffix(buf.Bytes(), []byte("\n"))
	mac := hmac.New(sha512.New, ipnSecret)
	mac.Write(canonical)
	want := hex.EncodeToString(mac.Sum(nil))
	return hmac.Equal([]byte(want), []byte(strings.ToLower(signature)))
}

// In a handler: VerifyCompat(body, r.Header.Get("X-Turmite-Sig"), secret)
```

### Ruby

```ruby
require "json"
require "openssl"

def sort_keys(value)
  case value
  when Hash then value.keys.sort.to_h { |k| [k, sort_keys(value[k])] }
  when Array then value.map { |v| sort_keys(v) }
  else value
  end
end

def verify_compat(raw, signature, ipn_secret)
  canonical = JSON.generate(sort_keys(JSON.parse(raw)))
  want = OpenSSL::HMAC.hexdigest("SHA512", ipn_secret, canonical)
  OpenSSL.secure_compare(want, signature.to_s.downcase)
end

# Sinatra: verify_compat(request.body.read, request.env["HTTP_X_TURMITE_SIG"], ENV.fetch("TM_IPN_SECRET"))
```

### Small numbers

A JSON parser that changes the text of a number breaks this check. Turmite writes numbers as JavaScript does: `25`, `0.00041235`, `0.000001`, and an exponent only below 0.0000001 or from 1e21 (`1.5e-7`, `1e+21`).

- The Node.js and Go examples keep the text of each number. They work for every amount.
- The PHP, Python and Ruby examples work for integers and for decimals from 0.0001. They can refuse a valid delivery with a smaller number. For such amounts, check the timestamp signature.

## Test your check

1. Add your URL as an endpoint on the **Webhooks** page. Use the signing secret that the page shows.
2. Click **Send test**.
3. Look under **Deliveries**. The status must be **Delivered**, with `HTTP 200`.

When the check fails:

- The framework parsed the body before your check. Read the raw bytes, for example with `express.raw()`.
- The secret is the wrong one or has extra spaces. An `ipn_callback_url` uses the IPN secret. An endpoint uses its own secret.
- The clock of your server is wrong. Turn on time synchronization.

## Next

- [Webhooks](/docs/webhooks/#handle-events-safely): what to do with a verified event.
