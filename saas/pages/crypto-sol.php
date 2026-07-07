<?php
require_once __DIR__ . '/../api/config.php';
requireAuth();

$user = findUser('id', $_SESSION['user_id']);
if (!$user) { session_destroy(); header('Location: login.php'); exit; }

$wallet = $cryptoWallets['solana'] ?? '';
$chain = $cryptoChains['solana'] ?? [];
$prices = $cryptoPrices ?? [];
$subStatus = getSubscriptionStatus();

// Handle form submission
if ($_SERVER['REQUEST_METHOD'] === 'POST' && !empty($_POST['tx_hash']) && !empty($_POST['plan'])) {
    $txHash = trim($_POST['tx_hash']);
    $plan = $_POST['plan'];
    $amount = $prices[$plan]['usd'] ?? 50;
    
    // Check for duplicate tx hash
    $existing = getCryptoPayments(null, 9999);
    $dup = false;
    foreach ($existing as $p) {
        if (strcasecmp($p['tx_hash'], $txHash) === 0) {
            $dup = true;
            break;
        }
    }
    
    if (!$dup) {
        $paymentId = createCryptoPayment($_SESSION['user_id'], 'solana', $amount, $txHash, $plan, 'Submitted via Solana payment page');
        if ($paymentId) {
            // Send admin email notification
            try {
                require_once __DIR__ . '/../api/mailer.php';
                $mailer = new HelionMailer();
                $blocks = [
                    '<p style="color:#e2e8f0;font-size:1rem;line-height:1.6;margin:0;">A new crypto payment has been submitted for verification.</p>',
                    '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>User:</strong> ' . sanitize($user['username']) . ' (' . sanitize($user['email']) . ')</p>',
                    '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>Chain:</strong> Solana</p>',
                    '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>Amount:</strong> $' . $amount . '</p>',
                    '<p style="color:#94a3b8;font-size:0.95rem;line-height:1.6;margin:0;"><strong>TX Hash:</strong> ' . sanitize($txHash) . '</p>'
                ];
                $adminUser = findUser('username', 'admin');
                if ($adminUser) {
                    $mailer->send($adminUser['email'], 'New Crypto Payment - Verification Required', $mailer->buildEmail('New Crypto Payment', $blocks));
                }
            } catch (Exception $e) {}
            
            $_SESSION['success'] = 'Transaction submitted! An admin will verify it shortly.';
            header('Location: crypto-sol.php');
            exit;
        } else {
            $_SESSION['error'] = 'Failed to submit transaction. Please try again.';
        }
    } else {
        $_SESSION['error'] = 'This transaction hash has already been submitted.';
    }
}

$userPayments = getUserCryptoPayments($_SESSION['user_id']);
$userSolPayments = array_filter($userPayments, fn($p) => $p['chain'] === 'solana');

?><!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Solana Payment | Helion Studio</title>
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
.container {max-width:960px;margin:0 auto;padding:0 24px;}
a {color:var(--accent);text-decoration:none;}

/* Header */
header {background:var(--bg-secondary);border-bottom:1px solid var(--border);padding:16px 0;position:sticky;top:0;z-index:100;}
nav {display:flex;align-items:center;justify-content:space-between;}
.logo {font-size:1.3rem;font-weight:800;color:var(--text-primary);}
.logo span {color:var(--accent);}
.nav-links {display:flex;align-items:center;gap:20px;list-style:none;}
.nav-links a {color:var(--text-secondary);font-size:0.9rem;font-weight:500;}
.nav-links a:hover {color:var(--accent);}

/* Buttons */
.btn {display:inline-flex;align-items:center;gap:8px;padding:10px 22px;border:none;border-radius:var(--radius);font-weight:600;font-size:0.9rem;cursor:pointer;transition:all .2s;text-decoration:none;}
.btn-primary {background:var(--accent);color:#000;}
.btn-primary:hover {background:var(--accent-light);transform:translateY(-2px);box-shadow:var(--shadow-glow);}
.btn-secondary {background:transparent;color:var(--accent);border:2px solid var(--accent);}
.btn-secondary:hover {background:var(--accent);color:#000;}
.btn:disabled {opacity:0.5;cursor:not-allowed;transform:none!important;}
.btn-sm {padding:6px 14px;font-size:0.8rem;}

/* Hero */
.hero {text-align:center;padding:60px 0 30px;position:relative;overflow:hidden;}
.hero-bg {position:absolute;top:0;left:0;width:100%;height:100%;background:radial-gradient(ellipse at 50% 0%,rgba(0,212,170,0.08) 0%,transparent 60%);pointer-events:none;}
.hero h1 {font-size:clamp(1.8rem,4vw,2.6rem);font-weight:800;line-height:1.1;margin-bottom:12px;}
.hero h1 span {color:var(--accent);}
.hero p {color:var(--text-secondary);max-width:500px;margin:0 auto;font-size:1.05rem;}

/* Alerts */
.alert {padding:14px 18px;border-radius:var(--radius);margin-bottom:20px;font-size:0.95rem;display:flex;align-items:center;gap:10px;}
.alert-error {background:rgba(239,68,68,0.1);border:1px solid rgba(239,68,68,0.3);color:var(--error);}
.alert-success {background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.3);color:var(--success);}

/* Chain Card */
.chain-card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:32px;margin-bottom:24px;text-align:center;}
.chain-icon {width:64px;height:64px;border-radius:50%;background:linear-gradient(135deg,#9945ff,#14f195);display:flex;align-items:center;justify-content:center;margin:0 auto 16px;font-size:1.8rem;}
.chain-name {font-size:1.3rem;font-weight:700;margin-bottom:4px;}
.chain-token {color:var(--text-secondary);font-size:0.9rem;margin-bottom:20px;}

/* QR Section */
.qr-section {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:24px;margin-bottom:24px;}
.qr-wrap {display:flex;align-items:center;gap:24px;flex-wrap:wrap;justify-content:center;}
.qr-img {background:#fff;padding:12px;border-radius:8px;}
.qr-img img {width:200px;height:200px;display:block;}
.address-box {flex:1;min-width:280px;max-width:500px;}
.address-label {font-size:0.8rem;color:var(--text-muted);text-transform:uppercase;letter-spacing:0.05em;margin-bottom:8px;}
.address-value {background:var(--bg-primary);border:1px solid var(--border);border-radius:8px;padding:12px 16px;font-family:monospace;font-size:0.85rem;color:var(--text-secondary);word-break:break-all;margin-bottom:12px;}
.confirm-time {font-size:0.85rem;color:var(--text-muted);margin-top:8px;}
.confirm-time strong {color:var(--accent);}

/* Copy feedback */
.copy-feedback {color:var(--success);font-size:0.85rem;margin-top:6px;opacity:0;transition:opacity .3s;}
.copy-feedback.show {opacity:1;}

/* Pricing Tiers */
.tiers-grid {display:grid;grid-template-columns:repeat(3,1fr);gap:20px;margin-bottom:24px;}
@media(max-width:768px){.tiers-grid {grid-template-columns:1fr;}}
.tier-card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:24px;cursor:pointer;transition:all .2s;position:relative;}
.tier-card:hover {border-color:var(--accent);box-shadow:var(--shadow-glow);transform:translateY(-2px);}
.tier-card.selected {border-color:var(--accent);box-shadow:0 0 0 2px var(--accent),var(--shadow-glow);}
.tier-name {font-size:0.85rem;text-transform:uppercase;letter-spacing:0.08em;color:var(--text-muted);margin-bottom:8px;font-weight:600;}
.tier-price {font-size:2.2rem;font-weight:800;line-height:1;}
.tier-price span {font-size:0.95rem;color:var(--text-muted);font-weight:400;}
.tier-crypto {color:var(--accent);font-size:0.9rem;font-weight:600;margin-top:8px;font-family:monospace;}
.tier-desc {color:var(--text-secondary);font-size:0.85rem;margin-top:8px;}
.tier-radio {position:absolute;top:12px;right:12px;width:20px;height:20px;border:2px solid var(--border);border-radius:50%;display:flex;align-items:center;justify-content:center;}
.tier-card.selected .tier-radio {border-color:var(--accent);background:var(--accent);}
.tier-radio::after {content:'';width:8px;height:8px;background:#000;border-radius:50%;display:none;}
.tier-card.selected .tier-radio::after {display:block;}

/* Instructions */
.instructions {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:24px;margin-bottom:24px;}
.instructions h3 {font-size:1.1rem;margin-bottom:12px;color:var(--accent);}
.instructions ol {margin-left:20px;color:var(--text-secondary);font-size:0.9rem;}
.instructions li {margin-bottom:8px;}
.instructions .warn {color:var(--warning);font-size:0.85rem;margin-top:12px;}

/* Submit Form */
.submit-form {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:24px;margin-bottom:24px;}
.submit-form h3 {font-size:1.1rem;margin-bottom:16px;}
.form-group {margin-bottom:16px;}
.form-group label {display:block;font-size:0.85rem;color:var(--text-muted);margin-bottom:6px;}
.form-group input, .form-group select {width:100%;background:var(--bg-primary);border:1px solid var(--border);border-radius:8px;padding:12px 16px;color:var(--text-primary);font-size:0.9rem;font-family:inherit;}
.form-group input:focus, .form-group select:focus {outline:none;border-color:var(--accent);}

/* Payment History */
.history-table {width:100%;border-collapse:collapse;font-size:0.9rem;margin-top:16px;}
.history-table th {text-align:left;padding:10px 12px;background:var(--bg-secondary);font-size:0.8rem;text-transform:uppercase;letter-spacing:0.05em;color:var(--text-muted);border-bottom:1px solid var(--border);}
.history-table td {padding:12px;border-bottom:1px solid var(--border);color:var(--text-secondary);}
.history-table tr:hover td {background:var(--bg-hover);}
.badge {display:inline-block;padding:3px 10px;border-radius:20px;font-size:0.75rem;font-weight:700;}
.badge-pending {background:rgba(245,158,11,0.1);color:var(--warning);border:1px solid rgba(245,158,11,0.3);}
.badge-verified {background:rgba(16,185,129,0.1);color:var(--success);border:1px solid rgba(16,185,129,0.3);}
.badge-rejected {background:rgba(239,68,68,0.1);color:var(--error);border:1px solid rgba(239,68,68,0.3);}

/* Nav pills */
.nav-pills {display:flex;gap:10px;flex-wrap:wrap;margin-bottom:24px;}
.nav-pill {padding:8px 16px;border-radius:20px;border:1px solid var(--border);color:var(--text-secondary);font-size:0.85rem;font-weight:500;transition:all .2s;}
.nav-pill:hover {border-color:var(--accent);color:var(--accent);}
.nav-pill.active {background:var(--accent);color:#000;border-color:var(--accent);}
</style>
</head>
<body>

<header>
<div class="container">
<nav>
<a href="../index.html" class="logo">Helion <span>Studio</span></a>
<ul class="nav-links">
<li><a href="dashboard.php">Dashboard</a></li>
<li><a href="pricing.php">Pricing</a></li>
<li><a href="subscription.php">Subscription</a></li>
<li><a href="../api/auth.php?action=logout">Logout</a></li>
</ul>
</nav>
</div>
</header>

<section class="hero">
<div class="hero-bg"></div>
<div class="container" style="position:relative;z-index:1;">
<h1>Pay with <span>Solana</span></h1>
<p>Send USDC or SOL to upgrade your Helion account. Fast, secure, and decentralized.</p>
</div>
</section>

<div class="container">

<!-- Chain Navigation -->
<div class="nav-pills">
<a href="crypto-evm.php" class="nav-pill">EVM Chains</a>
<a href="crypto-btc.php" class="nav-pill">Bitcoin</a>
<a href="crypto-sol.php" class="nav-pill active">Solana</a>
<a href="crypto-tron.php" class="nav-pill">Tron</a>
</div>

<?php if (!empty($_SESSION['error'])): ?>
<div class="alert alert-error">&#9888; <?php echo sanitize($_SESSION['error']); unset($_SESSION['error']); ?></div>
<?php endif; ?>
<?php if (!empty($_SESSION['success'])): ?>
<div class="alert alert-success">&#127942; <?php echo sanitize($_SESSION['success']); unset($_SESSION['success']); ?></div>
<?php endif; ?>

<!-- Chain Info -->
<div class="chain-card">
<div class="chain-icon">&#9729;</div>
<div class="chain-name">Solana</div>
<div class="chain-token">Accepted: <?php echo sanitize($chain['token'] ?? 'USDC/SOL'); ?></div>
<div class="confirm-time">Typical confirmation: <strong><?php echo sanitize($chain['confirmTime'] ?? '~5-20 sec'); ?></strong></div>
</div>

<!-- QR Code & Address -->
<div class="qr-section">
<div class="qr-wrap">
<div class="qr-img">
<img src="https://chart.googleapis.com/chart?cht=qr&chs=250x250&chl=<?php echo urlencode($wallet); ?>" alt="Solana QR Code">
</div>
<div class="address-box">
<div class="address-label">Solana Address</div>
<div class="address-value" id="solAddress"><?php echo sanitize($wallet); ?></div>
<button class="btn btn-secondary btn-sm" onclick="copyAddress()">&#128203; Copy Address</button>
<div class="copy-feedback" id="copyFeedback">&#10003; Address copied to clipboard!</div>
</div>
</div>
</div>

<!-- Pricing Tiers -->
<h2 style="font-size:1.2rem;margin-bottom:16px;">Select a Plan</h2>
<form method="POST" action="" id="paymentForm" onsubmit="return validateForm()">
<div class="tiers-grid">
<div class="tier-card" data-plan="6month" onclick="selectTier(this)">
<div class="tier-radio"></div>
<div class="tier-name">6-Month Premium</div>
<div class="tier-price">$50<span> USD</span></div>
<div class="tier-crypto">&#8776; <?php echo sanitize($prices['6month']['sol'] ?? '0.25'); ?> SOL</div>
<div class="tier-desc">Full access for 6 months</div>
</div>
<div class="tier-card" data-plan="1year" onclick="selectTier(this)">
<div class="tier-radio"></div>
<div class="tier-name">1-Year Premium</div>
<div class="tier-price">$100<span> USD</span></div>
<div class="tier-crypto">&#8776; <?php echo sanitize($prices['1year']['sol'] ?? '0.50'); ?> SOL</div>
<div class="tier-desc">Best value - save vs monthly</div>
</div>
<div class="tier-card" data-plan="lifetime" onclick="selectTier(this)">
<div class="tier-radio"></div>
<div class="tier-name">Lifetime Premium</div>
<div class="tier-price">$500<span> USD</span></div>
<div class="tier-crypto">&#8776; <?php echo sanitize($prices['lifetime']['sol'] ?? '2.50'); ?> SOL</div>
<div class="tier-desc">Pay once, keep forever</div>
</div>
</div>
<input type="hidden" name="plan" id="selectedPlan" value="">

<!-- Instructions -->
<div class="instructions">
<h3>&#128161; How to Pay with Solana</h3>
<ol>
<li>Select your plan above.</li>
<li>Copy the Solana address or scan the QR code with your wallet (Phantom, Solflare, etc.).</li>
<li>Send <strong>USDC (SPL)</strong> or <strong>SOL</strong> equivalent to the shown amount.</li>
<li>Wait for the transaction to confirm (usually 5-20 seconds).</li>
<li>Paste your transaction signature below and click Submit.</li>
</ol>
<p class="warn">&#9888; Important: Only send USDC (SPL) or SOL on the Solana network. Sending from other networks will result in permanent loss of funds.</p>
</div>

<!-- Submit Form -->
<div class="submit-form">
<h3>&#128221; Submit Transaction</h3>
<div class="form-group">
<label for="tx_hash">Transaction Signature (tx hash)</label>
<input type="text" name="tx_hash" id="tx_hash" placeholder="Enter your Solana transaction signature..." required>
</div>
<button type="submit" class="btn btn-primary" style="width:100%;justify-content:center;">Submit for Verification</button>
<p style="color:var(--text-muted);font-size:0.8rem;margin-top:12px;text-align:center;">An admin will verify your payment and upgrade your account within 24 hours.</p>
</div>
</form>

<!-- Payment History -->
<?php if (!empty($userSolPayments)): ?>
<div class="submit-form">
<h3>&#128230; Your Solana Payments</h3>
<table class="history-table">
<thead>
<tr>
<th>Date</th>
<th>Amount</th>
<th>TX Hash</th>
<th>Status</th>
</tr>
</thead>
<tbody>
<?php foreach (array_slice($userSolPayments, 0, 10) as $p): ?>
<tr>
<td><?php echo !empty($p['created_at']) ? date('M j, Y H:i', $p['created_at']) : 'N/A'; ?></td>
<td>$<?php echo number_format($p['amount_usd'] ?? 0, 2); ?></td>
<td><a href="<?php echo sanitize($chain['explorer'] ?? 'https://solscan.io/tx/') . sanitize($p['tx_hash'] ?? ''); ?>" target="_blank" style="font-family:monospace;font-size:0.8rem;"><?php echo sanitize(substr($p['tx_hash'] ?? '', 0, 12) . '...'); ?></a></td>
<td>
<?php if ($p['status'] === 'pending'): ?>
<span class="badge badge-pending">Pending</span>
<?php elseif ($p['status'] === 'verified'): ?>
<span class="badge badge-verified">Verified</span>
<?php else: ?>
<span class="badge badge-rejected">Rejected</span>
<?php endif; ?>
</td>
</tr>
<?php endforeach; ?>
</tbody>
</table>
</div>
<?php endif; ?>

</div>

<script>
function selectTier(el) {
    document.querySelectorAll('.tier-card').forEach(c => c.classList.remove('selected'));
    el.classList.add('selected');
    document.getElementById('selectedPlan').value = el.dataset.plan;
}
// Select first tier by default
document.querySelector('.tier-card').click();

function copyAddress() {
    const addr = document.getElementById('solAddress').textContent.trim();
    if (navigator.clipboard) {
        navigator.clipboard.writeText(addr).then(() => showCopyFeedback());
    } else {
        const ta = document.createElement('textarea');
        ta.value = addr;
        document.body.appendChild(ta);
        ta.select();
        document.execCommand('copy');
        document.body.removeChild(ta);
        showCopyFeedback();
    }
}
function showCopyFeedback() {
    const fb = document.getElementById('copyFeedback');
    fb.classList.add('show');
    setTimeout(() => fb.classList.remove('show'), 2500);
}
function validateForm() {
    const plan = document.getElementById('selectedPlan').value;
    if (!plan) {
        alert('Please select a plan tier.');
        return false;
    }
    const tx = document.getElementById('tx_hash').value.trim();
    if (tx.length < 10) {
        alert('Please enter a valid transaction signature.');
        return false;
    }
    return true;
}
</script>

</body>
</html>
