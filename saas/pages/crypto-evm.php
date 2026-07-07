<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Crypto Payment (EVM) | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--accent-light:#33e0bb;--accent-glow:rgba(0,212,170,0.3);
  --text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--warning:#f59e0b;--success:#10b981;
  --radius:10px;--shadow:0 4px 24px rgba(0,0,0,0.5);
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;line-height:1.6;}
.container {max-width:1000px;margin:0 auto;padding:0 24px;}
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
.btn-primary:hover {background:var(--accent-light);transform:translateY(-2px);box-shadow:0 0 30px rgba(0,212,170,0.15);}
.btn-secondary {background:transparent;color:var(--accent);border:2px solid var(--accent);}
.btn-secondary:hover {background:var(--accent);color:#000;}
.btn:disabled {opacity:0.5;cursor:not-allowed;}
.btn-sm {padding:6px 14px;font-size:0.8rem;}

.hero {text-align:center;padding:60px 0 30px;}
.hero h1 {font-size:clamp(1.8rem,5vw,2.8rem);font-weight:800;line-height:1.1;margin-bottom:12px;}
.hero h1 span {color:var(--accent);}
.hero p {color:var(--text-secondary);max-width:500px;margin:0 auto;font-size:1.05rem;}

.section {padding:30px 0;}
.section-title {font-size:1.4rem;font-weight:800;margin-bottom:16px;}

.grid-3 {display:grid;grid-template-columns:repeat(3,1fr);gap:20px;}
@media(max-width:768px){.grid-3 {grid-template-columns:1fr;}}
.card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:24px;position:relative;transition:all .3s;}
.card:hover {border-color:var(--accent);box-shadow:0 0 30px rgba(0,212,170,0.15);}
.card.popular {border-color:var(--accent);box-shadow:0 0 0 1px var(--accent),0 0 30px rgba(0,212,170,0.15);}
.badge-popular {position:absolute;top:-12px;left:50%;transform:translateX(-50%);background:var(--accent);color:#000;padding:4px 16px;border-radius:20px;font-size:0.75rem;font-weight:700;}
.plan-name {font-size:0.85rem;text-transform:uppercase;letter-spacing:0.08em;color:var(--text-muted);margin-bottom:8px;font-weight:600;}
.plan-price {font-size:2.5rem;font-weight:800;line-height:1;}
.plan-price span {font-size:0.9rem;color:var(--text-muted);font-weight:400;}
.plan-desc {color:var(--text-secondary);font-size:0.9rem;margin:12px 0 20px;}

.chain-grid {display:grid;grid-template-columns:repeat(2,1fr);gap:16px;margin-top:20px;}
@media(max-width:600px){.chain-grid {grid-template-columns:1fr;}}
.chain-card {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:20px;cursor:pointer;transition:all .2s;display:flex;align-items:center;gap:16px;}
.chain-card:hover {border-color:var(--accent);}
.chain-card.active {border-color:var(--accent);background:rgba(0,212,170,0.05);}
.chain-icon {width:44px;height:44px;border-radius:50%;background:var(--bg-hover);display:flex;align-items:center;justify-content:center;font-weight:800;font-size:0.8rem;color:var(--accent);flex-shrink:0;}
.chain-info h4 {font-size:1rem;margin-bottom:2px;}
.chain-info p {font-size:0.8rem;color:var(--text-muted);margin:0;}

.qr-wrap {text-align:center;margin:24px 0;}
.qr-wrap img {border-radius:var(--radius);border:2px solid var(--border);background:#fff;padding:8px;}
.address-box {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:14px 16px;display:flex;align-items:center;justify-content:space-between;gap:12px;margin-top:16px;}
.address-text {font-family:monospace;font-size:0.85rem;word-break:break-all;color:var(--text-secondary);}
.copy-btn {background:transparent;color:var(--accent);border:1px solid var(--accent);padding:6px 14px;border-radius:6px;font-size:0.8rem;cursor:pointer;flex-shrink:0;}
.copy-btn:hover {background:var(--accent);color:#000;}

.form-group {margin-bottom:20px;}
.form-group label {display:block;font-size:0.85rem;font-weight:600;margin-bottom:6px;color:var(--text-secondary);}
.form-group input, .form-group select, .form-group textarea {width:100%;padding:12px 16px;background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);color:var(--text-primary);font-size:0.95rem;font-family:inherit;}
.form-group input:focus, .form-group select:focus, .form-group textarea:focus {outline:none;border-color:var(--accent);}
.form-group textarea {resize:vertical;min-height:80px;}

.alert {padding:12px 16px;border-radius:var(--radius);margin-bottom:16px;font-size:0.9rem;}
.alert-error {background:rgba(239,68,68,0.1);border:1px solid rgba(239,68,68,0.3);color:var(--error);}
.alert-success {background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.3);color:var(--success);}
.alert-warning {background:rgba(245,158,11,0.1);border:1px solid rgba(245,158,11,0.3);color:var(--warning);}

.instructions {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:20px;margin-bottom:20px;}
.instructions h3 {font-size:1rem;margin-bottom:10px;color:var(--accent);}
.instructions ol {padding-left:18px;color:var(--text-secondary);font-size:0.9rem;}
.instructions li {margin-bottom:6px;}

.chain-selector {display:none;}
.chain-selector.active {display:block;}

.nav-crypto {display:flex;gap:8px;flex-wrap:wrap;margin:20px 0;}
.nav-crypto a {background:var(--bg-secondary);border:1px solid var(--border);padding:8px 16px;border-radius:var(--radius);font-size:0.85rem;color:var(--text-secondary);}
.nav-crypto a:hover, .nav-crypto a.active {border-color:var(--accent);color:var(--accent);}

.confirm-time {display:inline-block;padding:3px 10px;border-radius:6px;font-size:0.75rem;font-weight:600;background:rgba(0,212,170,0.1);color:var(--accent);border:1px solid rgba(0,212,170,0.3);}
.status-badge {display:inline-block;padding:4px 12px;border-radius:20px;font-size:0.75rem;font-weight:700;}
.status-pending {background:rgba(245,158,11,0.1);border:1px solid rgba(245,158,11,0.3);color:var(--warning);}
.status-verified {background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.3);color:var(--success);}
.status-rejected {background:rgba(239,68,68,0.1);border:1px solid rgba(239,68,68,0.3);color:var(--error);}

.payment-history {margin-top:20px;}
.payment-history h3 {font-size:1rem;margin-bottom:12px;}
.history-table {width:100%;border-collapse:collapse;font-size:0.85rem;}
.history-table th {text-align:left;padding:10px 12px;background:var(--bg-secondary);color:var(--text-muted);font-size:0.75rem;text-transform:uppercase;letter-spacing:0.05em;border-bottom:1px solid var(--border);}
.history-table td {padding:10px 12px;border-bottom:1px solid var(--border);color:var(--text-secondary);}
.history-table tr:hover td {background:var(--bg-hover);}
.history-table a {color:var(--accent);}
</style>
</head>
<body>

<?php
require_once __DIR__ . '/../api/config.php';
requireAuth();

$user = findUser('id', $_SESSION['user_id']);
$selectedChain = $_GET['chain'] ?? 'ethereum';
$evmChains = ['ethereum','bnb','polygon','linea','base','arbitrum','optimism'];
if (!in_array($selectedChain, $evmChains)) $selectedChain = 'ethereum';

$wallet = $cryptoWallets[$selectedChain] ?? '';
$chainInfo = $cryptoChains[$selectedChain] ?? [];
$history = getUserCryptoPayments($_SESSION['user_id']);
$history = array_filter($history, fn($p) => in_array($p['chain'], $evmChains));

$qrUrl = 'https://chart.googleapis.com/chart?cht=qr&chs=220x220&chl=' . urlencode($wallet);
$explorer = $chainInfo['explorer'] ?? '';

// Handle form submission
$message = '';
$error = '';
if ($_SERVER['REQUEST_METHOD'] === 'POST' && !empty($_POST['tx_hash'])) {
    $txHash = trim($_POST['tx_hash']);
    $amount = (float)($_POST['amount'] ?? 0);
    $tier = $_POST['tier'] ?? '';
    
    if (strlen($txHash) < 10) {
        $error = 'Please enter a valid transaction hash.';
    } else {
        $existing = getCryptoPaymentByHash($txHash);
        if ($existing) {
            $error = 'This transaction hash has already been submitted.';
        } else {
            $paymentId = createCryptoPayment($_SESSION['user_id'], $selectedChain, $amount, $txHash);
            if ($paymentId) {
                $message = 'Payment submitted successfully! Our team will verify your transaction within 24 hours.';
                // Refresh history
                $history = getUserCryptoPayments($_SESSION['user_id']);
                $history = array_filter($history, fn($p) => in_array($p['chain'], $evmChains));
                
                // Notify admin
                try {
                    require_once __DIR__ . '/../api/mailer.php';
                    $mailer = new HelionMailer();
                    $subject = 'New EVM Crypto Payment - Helion Studio';
                    $body = '<p>User: ' . sanitize($user['username']) . '<br>Chain: ' . sanitize($selectedChain) . '<br>Amount: $' . number_format($amount, 2) . '<br>Tx: ' . sanitize($txHash) . '</p>';
                    $mailer->send('admin@helion-lang.dev', $subject, $body);
                } catch (Exception $e) {}
            } else {
                $error = 'Failed to submit payment. Please try again.';
            }
        }
    }
}
?>

<header>
<div class="container">
<nav>
<a href="../index.html" class="logo">Helion <span>Studio</span></a>
<ul class="nav-links">
<li><a href="../index.html">Emulator</a></li>
<li><a href="dashboard.php">Dashboard</a></li>
<li><a href="pricing.php">Pricing</a></li>
<li><a href="../api/auth.php?action=logout">Logout</a></li>
</ul>
</nav>
</div>
</header>

<section class="hero">
<div class="container">
<h1>Crypto Payment <span>EVM Chains</span></h1>
<p>Pay with cryptocurrency on Ethereum, BNB, Polygon, Linea, Base, Arbitrum, or Optimism.</p>
</div>
</section>

<div class="container">

<!-- Chain Navigation -->
<div class="nav-crypto">
<?php foreach ($evmChains as $ch): ?>
<a href="?chain=<?php echo $ch; ?>" class="<?php echo $ch === $selectedChain ? 'active' : ''; ?>"><?php echo $chainInfo['name'] ?? ucfirst($ch); ?></a>
<?php endforeach; ?>
</div>

<?php if ($error): ?>
<div class="alert alert-error">&#9888; <?php echo sanitize($error); ?></div>
<?php endif; ?>
<?php if ($message): ?>
<div class="alert alert-success">&#127942; <?php echo sanitize($message); ?></div>
<?php endif; ?>

<!-- Pricing Tiers -->
<section class="section" style="padding-top:0;">
<h2 class="section-title">Choose Your Plan</h2>
<div class="grid-3">
<div class="card">
<div class="plan-name">6-Month Premium</div>
<div class="plan-price">$50<span> USD</span></div>
<p class="plan-desc">Full access for 6 months. Best for short-term projects.</p>
<button class="btn btn-secondary" style="width:100%;" onclick="selectTier('50', '6month')">Select Plan</button>
</div>
<div class="card popular">
<div class="badge-popular">MOST POPULAR</div>
<div class="plan-name">1-Year Premium</div>
<div class="plan-price">$100<span> USD</span></div>
<p class="plan-desc">Full access for 1 year. Best value for dedicated developers.</p>
<button class="btn btn-primary" style="width:100%;" onclick="selectTier('100', '1year')">Select Plan</button>
</div>
<div class="card">
<div class="plan-name">Lifetime Premium</div>
<div class="plan-price">$500<span> USD</div>
<p class="plan-desc">Pay once, keep forever. All future updates included.</p>
<button class="btn btn-secondary" style="width:100%;" onclick="selectTier('500', 'lifetime')">Select Plan</button>
</div>
</div>
</section>

<!-- Payment Instructions & Address -->
<section class="section" style="padding-top:0;">
<div class="instructions">
<h3>&#128161; How to Pay on <?php echo sanitize($chainInfo['name'] ?? ucfirst($selectedChain)); ?></h3>
<ol>
<li>Select your plan above and click "Select Plan".</li>
<li>Send <strong><?php echo sanitize($chainInfo['token'] ?? 'USDT/USDC'); ?></strong> to the address below.</li>
<li>Make sure you're on the <strong><?php echo sanitize($chainInfo['name'] ?? ucfirst($selectedChain)); ?></strong> network.</li>
<li>Copy and paste the transaction hash (Tx Hash) from your wallet into the form below.</li>
<li>Click "Submit for Verification" and wait for admin approval (usually within 24 hours).</li>
</ol>
</div>

<div class="card" id="paymentForm" style="display:none;">
<div class="card-header" style="display:flex;justify-content:space-between;align-items:center;margin-bottom:16px;">
<h3 class="section-title" style="margin:0;">Payment Details</h3>
<span class="confirm-time"><?php echo sanitize($chainInfo['confirmTime'] ?? '~5-15 min'); ?> confirmation</span>
</div>

<div class="qr-wrap">
<img src="<?php echo $qrUrl; ?>" alt="QR Code for <?php echo sanitize($chainInfo['name'] ?? ''); ?>" width="220" height="220">
<p style="color:var(--text-muted);font-size:0.8rem;margin-top:8px;">Scan with your wallet app</p>
</div>

<div class="address-box">
<span class="address-text" id="walletAddress"><?php echo sanitize($wallet); ?></span>
<button class="copy-btn" onclick="copyAddress()">Copy</button>
</div>

<form method="POST" style="margin-top:24px;">
<input type="hidden" name="amount" id="amountInput" value="">
<input type="hidden" name="tier" id="tierInput" value="">
<div class="form-group">
<label>Selected Plan</label>
<input type="text" id="planDisplay" value="" readonly style="background:var(--bg-hover);color:var(--text-muted);">
</div>
<div class="form-group">
<label>Transaction Hash (Tx Hash)</label>
<input type="text" name="tx_hash" placeholder="0x..." required maxlength="128">
<small style="color:var(--text-muted);font-size:0.75rem;">Paste the transaction hash from your wallet after sending payment.</small>
</div>
<button type="submit" class="btn btn-primary" style="width:100%;">Submit for Verification</button>
</form>
</div>
</section>

<!-- Payment History -->
<?php if (!empty($history)): ?>
<section class="section payment-history" style="padding-top:0;">
<h3>Your <?php echo sanitize($chainInfo['name'] ?? 'EVM'); ?> Payment History</h3>
<table class="history-table">
<thead>
<tr><th>Date</th><th>Chain</th><th>Amount</th><th>Tx Hash</th><th>Status</th></tr>
</thead>
<tbody>
<?php foreach (array_slice($history, 0, 10) as $p): ?>
<tr>
<td><?php echo !empty($p['created_at']) ? date('M j, Y', $p['created_at']) : 'N/A'; ?></td>
<td><?php echo sanitize($p['chain'] ?? ''); ?></td>
<td>$<?php echo number_format((float)($p['amount_usd'] ?? 0), 2); ?></td>
<td>
<?php if ($explorer && !empty($p['tx_hash'])): ?>
<a href="<?php echo sanitize($explorer . $p['tx_hash']); ?>" target="_blank"><?php echo sanitize(substr($p['tx_hash'], 0, 12) . '...'); ?></a>
<?php else: ?>
<?php echo sanitize(substr($p['tx_hash'] ?? '', 0, 12) . '...'); ?>
<?php endif; ?>
</td>
<td>
<?php $status = $p['status'] ?? 'pending'; ?>
<span class="status-badge status-<?php echo $status; ?>"><?php echo ucfirst($status); ?></span>
</td>
</tr>
<?php endforeach; ?>
</tbody>
</table>
</section>
<?php endif; ?>

<div style="text-align:center;padding:40px 0;">
<a href="crypto-btc.php" class="btn btn-secondary btn-sm">Bitcoin</a>
<a href="crypto-sol.php" class="btn btn-secondary btn-sm">Solana</a>
<a href="crypto-tron.php" class="btn btn-secondary btn-sm">Tron</a>
<a href="pricing.php" class="btn btn-secondary btn-sm">Back to Pricing</a>
</div>

</div>

<script>
function selectTier(amount, tier) {
    document.getElementById('amountInput').value = amount;
    document.getElementById('tierInput').value = tier;
    const tierNames = {'6month': '6-Month Premium ($50)', '1year': '1-Year Premium ($100)', 'lifetime': 'Lifetime Premium ($500)'};
    document.getElementById('planDisplay').value = tierNames[tier] || '';
    document.getElementById('paymentForm').style.display = 'block';
    document.getElementById('paymentForm').scrollIntoView({behavior: 'smooth', block: 'start'});
}

function copyAddress() {
    const addr = document.getElementById('walletAddress').textContent;
    navigator.clipboard.writeText(addr).then(function() {
        const btn = document.querySelector('.copy-btn');
        btn.textContent = 'Copied!';
        setTimeout(function() { btn.textContent = 'Copy'; }, 2000);
    });
}
</script>

</body>
</html>
