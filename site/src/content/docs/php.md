---
title: PHP SDK
seoTitle: PHP SDK for crypto payments, Laravel, Symfony
description: Call the merchant API and verify webhooks from PHP, Laravel or Symfony with the turmite/sdk Composer package.
sidebarTitle: PHP SDK
---

`turmite/sdk` is the PHP client for the merchant API. It also verifies webhooks. The source is in [turmitehq/turmite-php](https://github.com/turmitehq/turmite-php).

## Requirements

- PHP 8.1 or later with the `curl` and `json` extensions. The package needs no other package.
- A Turmite server that your site can reach.
- An API key and the IPN secret of a Turmite project. See [Merchant API](/docs/merchant-api/#authentication) and [The secrets](/docs/webhooks/#the-secrets).

## Install

```bash
composer require turmite/sdk
```

## Create a client

```php
use Turmite\TurmiteClient;

$turmite = new TurmiteClient('https://pay.example.com', getenv('TURMITE_API_KEY'));
```

| Argument | Description |
|---|---|
| `baseUrl` | Your site URL, with its path if it has one. A checkout domain also works |
| `apiKey` | The project API key (`tm_…`) |
| `transport` | How requests are sent. The default is `new CurlTransport(timeout: 30)`, with the timeout in seconds. For your own PSR-18 client, see [Use a PSR-18 client](#use-a-psr-18-client) |

The client does not follow redirects, so use the final URL of your server.

## Create an invoice

```php
$invoice = $turmite->createInvoice(
    priceAmount: '25.00',
    priceCurrency: 'usd',
    orderId: 'ORDER-1001',
    orderDescription: 'Order 1001',
    ipnCallbackUrl: 'https://shop.example.com/turmite/ipn',
    successUrl: 'https://shop.example.com/orders/ORDER-1001',
    cancelUrl: 'https://shop.example.com/cart',
);

// Save $invoice->id with the order, then send the customer to the checkout.
header('Location: ' . $invoice->invoiceUrl, true, 303);
```

The names of the arguments and properties are those of the API in camel case: `price_amount` is `priceAmount`. Give an amount as a decimal string, an int or a float. The SDK returns each amount as a decimal string without an exponent, and each ID as a string.

## Create a payment

```php
$payment = $turmite->createPayment(
    priceAmount: '25.00',
    priceCurrency: 'usd',
    payCurrency: 'usdttrc20',
    orderId: 'ORDER-1001',
    ipnCallbackUrl: 'https://shop.example.com/turmite/ipn',
    idempotencyKey: 'ORDER-1001',
);

// Show these on your own page, or send the customer to $payment->paymentUrl.
echo $payment->payAddress, ' ', $payment->payAmount;

$latest = $turmite->getPayment($payment->paymentId);
```

## Verify webhooks

`Webhook::verify()` checks `x-turmite-timestamp` and `x-turmite-signature`, reads the body and returns a `WebhookEvent`. Give it the raw body, before JSON parsing.

```php
use Turmite\Webhook;
use Turmite\WebhookException;

try {
    $event = Webhook::verify(file_get_contents('php://input'), $_SERVER, getenv('TURMITE_IPN_SECRET'));
} catch (WebhookException $e) {
    http_response_code($e->httpStatus());
    exit($e->getMessage());
}

if ($event->payment?->isPaid()) {
    markOrderPaid($event->payment->orderId, $event->payment->paymentId);
}
```

| Method | Checks | Returns |
|---|---|---|
| `Webhook::verify($rawBody, $headers, $secret, $tolerance)` | `x-turmite-timestamp` and `x-turmite-signature` | A `WebhookEvent`. Throws `WebhookException` when a check fails |
| `Webhook::verifySignature($rawBody, $headers, $secret, $tolerance)` | The same headers | Nothing. For code that reads the body itself |
| `Webhook::verifyIpnSignature($rawBody, $signature, $secret)` | The key-sorted HMAC-SHA512 signature, default header `x-turmite-sig` | `true` or `false` |

`$headers` is `$_SERVER`, `getallheaders()`, or an array with a string or a list of strings for each name. `$tolerance` is the largest clock difference in seconds. The default is 300.

A `WebhookEvent` has these properties:

| Property | Value |
|---|---|
| `name` | The event, for example `payment.finished`, `payout.sent` or `test` |
| `payment` | The payment, or `null` for another event |
| `payout` | The payout, or `null` for another event |
| `deliveryId` | The delivery ID of a project endpoint event. `null` for an IPN |

`isPaid()` is `true` only for `finished`. Make `markOrderPaid` idempotent. See [Webhooks](/docs/webhooks/#handle-events-safely).

## Laravel

1. Add `TURMITE_URL`, `TURMITE_API_KEY` and `TURMITE_IPN_SECRET` to `.env`, and this to `config/services.php`:

   ```php
   'turmite' => [
       'url' => env('TURMITE_URL'),
       'key' => env('TURMITE_API_KEY'),
       'ipn_secret' => env('TURMITE_IPN_SECRET'),
   ],
   ```

2. Bind the client in `app/Providers/AppServiceProvider.php`:

   ```php
   public function register(): void
   {
       $this->app->singleton(TurmiteClient::class, fn () => new TurmiteClient(
           config('services.turmite.url'),
           config('services.turmite.key'),
       ));
   }
   ```

3. Add the routes to `routes/web.php`. The IPN route is outside the `web` group, so it has no session and no CSRF check:

   ```php
   Route::post('/orders/{order}/pay', [TurmiteController::class, 'pay']);
   Route::post('/turmite/ipn', [TurmiteController::class, 'ipn'])->withoutMiddleware('web')->name('turmite.ipn');
   ```

4. Add `app/Http/Controllers/TurmiteController.php`. The `orders` table has the columns `total`, `currency`, `turmite_invoice_id`, `turmite_payment_id` and `paid_at`. The example keeps the last invoice of an order. A customer who starts a payment two times can still pay the first invoice, so if your shop allows that, save each invoice ID of the order.

   ```php
   namespace App\Http\Controllers;

   use App\Models\Order;
   use Illuminate\Http\RedirectResponse;
   use Illuminate\Http\Request;
   use Illuminate\Http\Response;
   use Illuminate\Support\Facades\Log;
   use Turmite\TurmiteClient;
   use Turmite\TurmiteException;
   use Turmite\Webhook;
   use Turmite\WebhookException;

   class TurmiteController
   {
       public function pay(Order $order, TurmiteClient $turmite): RedirectResponse
       {
           try {
               $invoice = $turmite->createInvoice(
                   priceAmount: $order->total,
                   priceCurrency: $order->currency,
                   orderId: (string) $order->id,
                   orderDescription: "Order #{$order->id}",
                   ipnCallbackUrl: route('turmite.ipn'),
                   successUrl: url("/orders/{$order->id}"),
                   cancelUrl: url('/cart'),
               );
           } catch (TurmiteException $e) {
               Log::error('Turmite invoice failed', ['order' => $order->id, 'status' => $e->status, 'code' => $e->errorCode, 'message' => $e->getMessage()]);

               return back()->withErrors('The crypto payment could not start. Try again.');
           }
           $order->update(['turmite_invoice_id' => $invoice->id]);

           return redirect()->away($invoice->invoiceUrl);
       }

       public function ipn(Request $request): Response
       {
           try {
               $event = Webhook::verify($request->getContent(), $request->headers->all(), config('services.turmite.ipn_secret'));
           } catch (WebhookException $e) {
               return response($e->getMessage(), $e->httpStatus());
           }

           if ($event->payment?->isPaid()) {
               // The invoice has the price of the order. `paid_at` makes a repeated IPN harmless.
               $changed = Order::where('id', $event->payment->orderId)
                   ->where('turmite_invoice_id', $event->payment->invoiceId)
                   ->whereNull('paid_at')
                   ->update(['paid_at' => now(), 'turmite_payment_id' => $event->payment->paymentId]);
               Log::info('Turmite payment finished', ['payment' => $event->payment->paymentId, 'orders_changed' => $changed]);
           }

           return response('');
       }
   }
   ```

## Symfony

1. Set `TURMITE_URL`, `TURMITE_API_KEY` and `TURMITE_IPN_SECRET` in the environment, and add the client to `config/services.yaml`:

   ```yaml
   services:
     Turmite\TurmiteClient:
       arguments: ['%env(TURMITE_URL)%', '%env(TURMITE_API_KEY)%']
   ```

2. Add `src/Controller/TurmiteController.php`. It uses the same `orders` table through Doctrine DBAL.

   ```php
   namespace App\Controller;

   use Doctrine\DBAL\Connection;
   use Psr\Log\LoggerInterface;
   use Symfony\Component\DependencyInjection\Attribute\Autowire;
   use Symfony\Component\HttpFoundation\RedirectResponse;
   use Symfony\Component\HttpFoundation\Request;
   use Symfony\Component\HttpFoundation\Response;
   use Symfony\Component\Routing\Attribute\Route;
   use Symfony\Component\Routing\Generator\UrlGeneratorInterface;
   use Turmite\TurmiteClient;
   use Turmite\TurmiteException;
   use Turmite\Webhook;
   use Turmite\WebhookException;

   final class TurmiteController
   {
       public function __construct(
           private readonly Connection $db,
           private readonly LoggerInterface $logger,
       ) {}

       #[Route('/orders/{id}/pay', methods: ['POST'])]
       public function pay(int $id, Request $request, TurmiteClient $turmite, UrlGeneratorInterface $urls): Response
       {
           $order = $this->db->fetchAssociative('SELECT total, currency FROM orders WHERE id = ?', [$id]);
           if ($order === false) {
               return new Response('Order not found', 404);
           }

           try {
               $invoice = $turmite->createInvoice(
                   priceAmount: $order['total'],
                   priceCurrency: $order['currency'],
                   orderId: (string) $id,
                   orderDescription: "Order #{$id}",
                   ipnCallbackUrl: $urls->generate('turmite_ipn', [], UrlGeneratorInterface::ABSOLUTE_URL),
                   successUrl: $request->getUriForPath("/orders/{$id}"),
                   cancelUrl: $request->getUriForPath('/cart'),
               );
           } catch (TurmiteException $e) {
               $this->logger->error('Turmite invoice failed', ['order' => $id, 'status' => $e->status, 'code' => $e->errorCode, 'message' => $e->getMessage()]);

               return new Response('The crypto payment could not start. Try again.', 502);
           }
           $this->db->update('orders', ['turmite_invoice_id' => $invoice->id], ['id' => $id]);

           return new RedirectResponse($invoice->invoiceUrl, 303);
       }

       #[Route('/turmite/ipn', name: 'turmite_ipn', methods: ['POST'])]
       public function ipn(Request $request, #[Autowire('%env(TURMITE_IPN_SECRET)%')] string $secret): Response
       {
           try {
               $event = Webhook::verify($request->getContent(), $request->headers->all(), $secret);
           } catch (WebhookException $e) {
               return new Response($e->getMessage(), $e->httpStatus());
           }

           if ($event->payment?->isPaid()) {
               // The invoice has the price of the order. `paid_at` makes a repeated IPN harmless.
               $changed = $this->db->executeStatement(
                   'UPDATE orders SET paid_at = CURRENT_TIMESTAMP, turmite_payment_id = ? WHERE id = ? AND turmite_invoice_id = ? AND paid_at IS NULL',
                   [$event->payment->paymentId, $event->payment->orderId, $event->payment->invoiceId],
               );
               $this->logger->info('Turmite payment finished', ['payment' => $event->payment->paymentId, 'orders_changed' => $changed]);
           }

           return new Response();
       }
   }
   ```

## Methods

| Method | Endpoint |
|---|---|
| `status()` | `GET /v1/status` |
| `currencies()` | `GET /v1/currencies` |
| `fullCurrencies()` | `GET /v1/full-currencies` |
| `merchantCoins()` | `GET /v1/merchant/coins` |
| `minAmount($currencyFrom, $currencyTo, $fiatEquivalent)` | `GET /v1/min-amount` |
| `estimate($amount, $currencyFrom, $currencyTo)` | `GET /v1/estimate` |
| `createPayment(...)` | `POST /v1/payment` |
| `getPayment($paymentId)` | `GET /v1/payment/{payment_id}` |
| `listPayments(...)` | `GET /v1/payment` |
| `createInvoice(...)` | `POST /v1/invoice` |
| `createInvoicePayment($invoiceId, $payCurrency, $purchaseId)` | `POST /v1/invoice-payment` |
| `balance()` | `GET /v1/balance` |
| `auth($email, $password)` | `POST /v1/auth` |
| `createPayout($withdrawals, $ipnCallbackUrl, $token)` | `POST /v1/payout` |
| `verifyPayout($batchId, $verificationCode, $token)` | `POST /v1/payout/{batch_id}/verify` |
| `getPayout($batchId)` | `GET /v1/payout/{batch_id}` |
| `listPayouts(...)` | `GET /v1/payout` |
| `validateAddress($address, $currency)` | `POST /v1/payout/validate-address` |
| `payoutFee($currency, $amount)` | `GET /v1/payout/fee` |

`validateAddress()` returns nothing for a valid address and throws `TurmiteException` for another one.

## Payouts

`auth()` signs in a dashboard user and keeps the token for `createPayout()`, `verifyPayout()` and `listPayouts()`. The token is valid for 5 minutes. To use another token, pass `token`. `createPayout()` and `verifyPayout()` need a user who is a project admin.

```php
use Turmite\Withdrawal;

$turmite->auth('ops@example.com', $password);
$batch = $turmite->createPayout([
    new Withdrawal('TBMspfKq6FS8hXjXbxmFrpiN8xXmreBSmP', 'usdttrc20', '250.00', uniqueExternalId: 'refund-1042'),
]);
$turmite->verifyPayout($batch->id, $totpCode);
```

See [Payouts with the API](/docs/payouts-api/).

## Use a PSR-18 client

Pass a `Psr18Transport` with your client and its PSR-17 factories. This is an example with Guzzle. Set the timeout in your client.

```php
use GuzzleHttp\Client;
use GuzzleHttp\Psr7\HttpFactory;
use Turmite\Http\Psr18Transport;
use Turmite\TurmiteClient;

$factory = new HttpFactory();
$turmite = new TurmiteClient($url, $apiKey, new Psr18Transport(new Client(['timeout' => 20]), $factory, $factory));
```

## Errors

A failed request throws `TurmiteException`. It has `status` (the HTTP status, or `0` when no response came), `errorCode` and the message.

`errorCode` is the [API error code](/docs/errors/), for example `INVALID_REQUEST_PARAMS`. The SDK adds these codes of its own:

| Code | Cause |
|---|---|
| `NETWORK_ERROR` | The request failed before a response came. A timeout of a PSR-18 client also has this code |
| `TIMEOUT` | No response in time |
| `TOKEN_REQUIRED` | `createPayout()`, `verifyPayout()` or `listPayouts()` was called before `auth()` and without a token |
| `INVALID_RESPONSE` | The answer is not the documented JSON. Check that the URL is your Turmite server |
| `HTTP_<status>` | An error response without a JSON `code` |

`WebhookException` has a `failure`, a value of the enum `WebhookFailure`: `MissingHeader`, `InvalidTimestamp`, `TimestampOutOfRange`, `InvalidSignature` or `InvalidBody`. Its `httpStatus()` is the answer for Turmite: `400` for `InvalidBody`, `401` for the others.

## Test your integration

1. Connect your site to a Turmite install with `TURMITE_MODE=testnet`, or to one in [demo mode](/docs/quick-start/).
2. Pay a test order.
3. In Turmite, open **Webhooks** and check the response code under **Deliveries**.

## Troubleshooting

| Problem | Check |
|---|---|
| `HTTP_301` or `HTTP_302` | The base URL redirects. Use the final URL, for example with `https://` |
| `INVALID_RESPONSE` | The base URL is not a Turmite server, or a proxy answers for it |
| The IPN gets `401` | The IPN secret is wrong, the clock of your server is wrong, or your code changed the raw body |
| The IPN gets `419` in Laravel | The IPN route is in the `web` group. Add `->withoutMiddleware('web')` |

## Next

- [Webhooks](/docs/webhooks/): events, retries and safe handling.
- [Payment statuses](/docs/statuses/): what to do for each status.
- [Errors](/docs/errors/): when to retry a request.
