<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Crypto Payment - Bitcoin | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--accent-light:#33e0bb;--accent-glow:rgba(0,212,170,0.3);
  --text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--warning:#f59e0b;--success:#10b981;
  --radius:10px;--shadow:0 4px 24px rgba(0,0,0,0.5);
  --shadow-glow:0 0 30px rgba(0,212,170,0.15);
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;line-height:1.6;}
.container {max-width:800px;margin:0 auto;padding:0 24px;}
a {color:var(--accent);text-decoration:none;}

header {background:var(--bg-secondary);border-bottom:1px solid var(--border);padding:16px 0;position:sticky;top:0;z-index:100;}
nav {display:flex;align-items:center;justify-content:space-between;}
.logo {font-size:1.3rem;font-weight:800;color:var(--text-primary);}
.logo span {color:var(--accent);}
.nav-links {display:flex;align-items:center;gap:20px;list-style:none;}
.nav-links a {color:var(--text-secondary);font-size:0.9rem;font-weight:500;}
.nav-links a:hover {color:var(--accent);}

.btn {display:inline-flex;align-items:center;gap:8px;padding:10px 22px;border:none;border-radius:var(--radius);font-weight:600;font-size:0.9rem;cursor:pointer;transition:all .2s;text-decoration:none;}
.btn-primary {background:var(--accent);color:#000;}
.btn-primary:hover {background:var(--accent-light);transform:translateY(-2px);box-shadow:var(--shadow-glow);}
.btn-secondary {background:transparent;color:var(--accent);border:2px solid var(--accent);}
.btn-secondary:hover {background:var(--accent);color:#000;}

.section {padding:40px 0;}
.section-title {font-size:1.8rem;font-weight:800;margin-bottom:8px;}
.section-subtitle {color:var(--text-secondary);margin-bottom:32px;}

/* Payment Box */
.payment-box {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:28px;margin-bottom:24px;}
.payment-box h3 {margin-bottom:16px;color:var(--accent);font-size:1.1rem;}
.qr-wrap {text-align:center;margin:20px 0;}
.qr-wrap img {border-radius:8px;border:1px solid var(--border);padding:8px;background:#fff;}
.address-box {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:12px 16px;display:flex;align-items:center;gap:12px;word-break:break-all;font-family:monospace;font-size:0.85rem;margin:16px 0;}
.address-box button {flex-shrink:0;background:var(--bg-hover);border:1px solid var(--border);color:var(--accent);padding:4px 10px;border-radius:6px;cursor:pointer;font-size:0.75rem;}
.address-box button:hover {background:var(--accent);color:#000;}

/* Price Tiers */
.tier-grid {display:grid;grid-template-columns:repeat(3,1fr);gap:16px;margin-bottom:32px;}
@media(max-width:768px){.tier-grid {grid-template-columns:1fr;}}
.tier-card {background:var(--bg-card);border:2px solid var(--border);border-radius:var(--radius);padding:24px;cursor:pointer;transition:all .2s;text-align:center;}
.tier-card:hover {border-color:var(--accent);}
.tier-card.active {border-color:var(--accent);background:rgba(0,212,170,0.05);box-shadow:var(--shadow-glow);}
.tier-name {font-size:0.85rem;text-transform:uppercase;letter-spacing:0.08em;color:var(--text-muted);margin-bottom:8px;font-weight:600;}
.tier-price {font-size:2.2rem;font-weight:800;line-height:1;}
.tier-price span {font-size:0.85rem;color:var(--text-muted);font-weight:400;}
.tier-crypto {color:var(--text-secondary);font-size:0.85rem;margin-top:6px;}

/* Form */
.form-group {margin-bottom:20px;}
.form-group label {display:block;font-size:0.85rem;font-weight:600;margin-bottom:6px;color:var(--text-secondary);}
.form-group input {width:100%;padding:12px 16px;background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);color:var(--text-primary);font-size:0.95rem;}
.form-group input:focus {outline:none;border-color:var(--accent);}
.form-group small {display:block;color:var(--text-muted);font-size:0.8rem;margin-top:6px;}

.alert {padding:12px 16px;border-radius:var(--radius);margin-bottom:16px;font-size:0.9rem;}
.alert-error {background:rgba(239,68,68,0.1);border:1px solid rgba(239,68,68,0.3);color:var(--error);}
.alert-success {background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.3);color:var(--success);}

.confirm-time {display:inline-flex;align-items:center;gap:6px;color:var(--text-muted);font-size:0.85rem;margin-top:8px;}
.instructions {color:var(--text-secondary);font-size:0.9rem;line-height:1.7;margin:16px 0;}
.instructions strong {color:var(--accent);}
.back-link {display:inline-flex;align-items:center;gap:8px;color:var(--text-secondary);font-size:0.9rem;margin-top:24px;}
.back-link:hover {color:var(--accent);}
</style>
</head>
<body>

<?php
require_once __DIR__ . '/../api/config.php';
requireAuth();

$selectedTier = $_GET['tier'] ?? '6month';
if (!isset($cryptoPrices[$selectedTier])) $selectedTier = '6month';

$wallet = $cryptoWallets['bitcoin'];
$chainInfo = $cryptoChains['bitcoin'];
$qrUrl = 'https://api.qrserver.com/v1/create-qr-code/?size=200x200&data=' . urlencode($wallet);
$explorer = $chainInfo['explorer'];
?>

<header>
<div class="container">
<nav>
<a href="../index.html" class="logo">Helion <span>Studio</span></a>
<ul class="nav-links">
<li><a href="dashboard.php">Dashboard</a></li>
<li><a href="pricing.php">Pricing</a></li>
<li><a href="subscription.php">Subscription</a></li>
</ul>
</nav>
</div>
</header>

<section class="section">
<div class="container">

<h1 class="section-title">Pay with <span style="color:var(--accent);">Bitcoin</span></h1>
<p class="section-subtitle">Send BTC directly from your wallet. Choose a plan and submit your transaction ID.</p>

<?php if (!empty($_SESSION['error'])): ?>
<div class="alert alert-error"><?php echo sanitize($_SESSION['error']); unset($_SESSION['error']); ?></div>
<?php endif; ?>
<?php if (!empty($_SESSION['success'])): ?>
<div class="alert alert-success"><?php echo sanitize($_SESSION['success']); unset($_SESSION['success']); ?></div>
<?php endif; ?>

<!-- Payment Box -->
<div class="payment-box">
<h3>Bitcoin Payment Address</h3>
<div class="qr-wrap">
<img src="<?php echo $qrUrl; ?>" alt="Bitcoin QR Code" width="180" height="180">
</div>
<div class="address-box">
<span id="walletAddress"><?php echo $wallet; ?></span>
<button type="button" onclick="copyToClipboard('<?php echo $wallet; ?>')">Copy</button>
</div>
<div class="confirm-time">&#x23F3; Estimated confirmation: <strong><?php echo $chainInfo['confirmTime']; ?></strong></div>
<p class="instructions">
<strong>Instructions:</strong> Send the exact BTC amount for your chosen plan to the address above. After sending, copy the <strong>Transaction ID (TxID)</strong> from your wallet or a block explorer and paste it below. Please ensure you send enough to cover any network fees.
</p>
</div>

<!-- Price Tiers -->
<h3 style="margin-bottom:16px;font-size:1.1rem;">Select Plan</h3>
<div class="tier-grid">
<?php foreach ($cryptoPrices as $tierKey => $tierData):
    $isActive = $tierKey === $selectedTier;
    $label = ['6month'=>'6 Months','1year'=>'1 Year','lifetime'=>'Lifetime'][$tierKey] ?? $tierKey;
    $btcAmount = $tierData['btc'] ?? '0';
?>
<a href="?tier=<?php echo $tierKey; ?>" class="tier-card <?php echo $isActive ? 'active' : ''; ?>">
<div class="tier-name"><?php echo $label; ?></div>
<div class="tier-price">$<?php echo $tierData['usd']; ?></div>
<div class="tier-crypto"><?php echo $btcAmount; ?> BTC</div>
</a>
<?php endforeach; ?>
</div>

<!-- Submit Form -->
<div class="payment-box">
<h3>Submit Transaction ID</h3>
<form action="../api/crypto-verify.php" method="POST" onsubmit="return handleSubmit(this)">
<input type="hidden" name="action" value="submit">
<input type="hidden" name="chain" value="bitcoin">
<input type="hidden" name="tier" value="<?php echo $selectedTier; ?>">
<input type="hidden" name="amount_usd" value="<?php echo $cryptoPrices[$selectedTier]['usd']; ?>">

<div class="form-group">
<label for="tx_hash">Bitcoin Transaction ID (TxID)</label>
<input type="text" id="tx_hash" name="tx_hash" placeholder="bc1..." required>
<small>Enter the transaction ID from your wallet after sending BTC.</small>
</div>

<button type="submit" class="btn btn-primary" id="submitBtn" style="width:100%;justify-content:center;">
<span id="btnText">Submit Payment for Verification</span>
</button>
</form>
<div id="formResponse" style="margin-top:16px;"></div>
</div>

<a href="pricing.php" class="back-link">&#x2190; Back to Pricing</a>
</div>
</section>

<script>
function copyToClipboard(text) {
    if (navigator.clipboard) {
        navigator.clipboard.writeText(text).then(function() { alert('Address copied to clipboard!'); });
    } else {
        var ta = document.createElement('textarea'); ta.value = text; document.body.appendChild(ta); ta.select(); document.execCommand('copy'); document.body.removeChild(ta); alert('Address copied to clipboard!');
    }
}
function handleSubmit(form) {
    var btn = document.getElementById('submitBtn'); var txt = document.getElementById('btnText'); var resp = document.getElementById('formResponse');
    btn.disabled = true; txt.textContent = 'Submitting...';
    var xhr = new XMLHttpRequest(); xhr.open('POST', form.action, true);
    xhr.onreadystatechange = function() {
        if (xhr.readyState === 4) { btn.disabled = false; txt.textContent = 'Submit Payment for Verification';
            try { var res = JSON.parse(xhr.responseText);
                if (res.success) { resp.innerHTML = '<div class="alert alert-success">' + res.message + '</div>'; form.reset(); }
                else { resp.innerHTML = '<div class="alert alert-error">' + (res.error || 'An error occurred') + '</div>'; }
            } catch (e) { resp.innerHTML = '<div class="alert alert-error">Unexpected response. Please try again.</div>'; }
        }
    };
    xhr.send(new FormData(form)); return false;
}
</script>

</body>
</html>
