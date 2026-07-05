<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Dashboard | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--accent-light:#33e0bb;--text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--warning:#f59e0b;--success:#10b981;
  --radius:10px;--shadow:0 4px 24px rgba(0,0,0,0.5);
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;}
.container {max-width:1200px;margin:0 auto;padding:0 24px;}
header {background:var(--bg-secondary);border-bottom:1px solid var(--border);padding:16px 0;}
nav {display:flex;align-items:center;justify-content:space-between;}
.logo {font-size:1.3rem;font-weight:800;color:var(--text-primary);}
.logo span {color:var(--accent);}
.nav-links {display:flex;align-items:center;gap:20px;list-style:none;}
.nav-links a {color:var(--text-secondary);font-size:0.9rem;}
.nav-links a:hover {color:var(--accent);}
.user-menu {display:flex;align-items:center;gap:12px;}
.user-badge {background:rgba(0,212,170,0.1);border:1px solid rgba(0,212,170,0.3);color:var(--accent);padding:4px 12px;border-radius:20px;font-size:0.8rem;font-weight:600;}
.btn {padding:8px 18px;border:none;border-radius:var(--radius);font-weight:600;font-size:0.85rem;cursor:pointer;transition:all .2s;text-decoration:none;display:inline-block;}
.btn-primary {background:var(--accent);color:#000;}
.btn-secondary {background:transparent;color:var(--accent);border:2px solid var(--accent);}
.section {padding:40px 0;}
.section-title {font-size:1.8rem;font-weight:800;margin-bottom:8px;}
.grid-3 {display:grid;grid-template-columns:repeat(3,1fr);gap:20px;}
@media(max-width:768px){.grid-3 {grid-template-columns:1fr;}}
.card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:24px;}
.card h3 {margin-bottom:8px;color:var(--accent);}
.card p {color:var(--text-secondary);font-size:0.9rem;}
.stat-value {font-size:2.2rem;font-weight:800;font-family:monospace;}
.trial-bar {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:16px 24px;margin-bottom:24px;display:flex;align-items:center;justify-content:space-between;flex-wrap:wrap;gap:12px;}
.trial-info h3 {margin-bottom:4px;}
.trial-info p {color:var(--text-secondary);font-size:0.9rem;}
.progress-bar {width:200px;height:8px;background:var(--bg-hover);border-radius:4px;overflow:hidden;}
.progress-fill {height:100%;background:var(--accent);border-radius:4px;transition:width 0.5s;}
.empty-state {text-align:center;padding:60px 20px;color:var(--text-muted);}
</style>
</head>
<body>
<?php
require_once __DIR__ . '/../api/config.php';
requireAuth();

$user = findUser('id', $_SESSION['user_id']);
if (!$user) {
    session_destroy();
    header('Location: login.php');
    exit;
}

$trialLeft = trialDaysLeft();
$trialTotal = 7;
$trialPercent = max(0, min(100, ($trialLeft / $trialTotal) * 100));
?>

<header>
<div class="container">
<nav>
<div class="logo">Helion <span>Studio</span></div>
<ul class="nav-links">
<li><a href="../index.html">Emulator</a></li>
<li><a href="../index.html#arena">Arena</a></li>
<li><a href="../index.html#challenges">Challenges</a></li>
</ul>
<div class="user-menu">
<?php if (isTrialActive()): ?>
<span class="user-badge">Trial: <?php echo $trialLeft; ?> days left</span>
<?php elseif ($user['is_premium']): ?>
<span class="user-badge" style="background:rgba(16,185,129,0.1);border-color:rgba(16,185,129,0.3);color:var(--success);">Premium</span>
<?php else: ?>
<span class="user-badge" style="background:rgba(245,158,11,0.1);border-color:rgba(245,158,11,0.3);color:var(--warning);">Free</span>
<?php endif; ?>
<?php if (isAdmin()): ?>
<a href="admin.php" class="btn btn-secondary" style="padding:6px 14px;font-size:0.8rem;">Admin</a>
<?php endif; ?>
<a href="../api/auth.php?action=logout" class="btn btn-secondary">Logout</a>
</div>
</nav>
</div>
</header>

<section class="section">
<div class="container">
<div class="trial-bar">
<div class="trial-info">
<h3>Welcome back, <?php echo sanitize($_SESSION['username']); ?>!</h3>
<p><?php if (isTrialActive()): ?>Your free trial is active. Enjoy full access to all features.<?php elseif ($user['is_premium']): ?>You have premium access. Thank you for supporting Helion!<?php else: ?>Your trial has ended. <a href="register.php">Create a new account</a> for another 7-day trial.<?php endif; ?></p>
</div>
<div style="text-align:right;">
<div class="progress-bar"><div class="progress-fill" style="width:<?php echo $trialPercent; ?>%"></div></div>
<p style="color:var(--text-muted);font-size:0.8rem;margin-top:6px;"><?php echo $trialLeft; ?> / <?php echo $trialTotal; ?> days</p>
</div>
</div>

<div class="grid-3">
<div class="card">
<div class="stat-value" style="color:var(--accent);"><?php echo $user['login_count'] ?? 0; ?></div>
<p>Total Logins</p>
</div>
<div class="card">
<div class="stat-value" style="color:var(--accent);">0</div>
<p>Challenges Solved</p>
</div>
<div class="card">
<div class="stat-value" style="color:var(--accent);">0</div>
<p>Code Snippets</p>
</div>
</div>

<h2 class="section-title" style="margin-top:40px;">Quick Actions</h2>
<div class="grid-3">
<div class="card" style="cursor:pointer;" onclick="location.href='../index.html#emulator'">
<h3>&#128187; Launch Emulator</h3>
<p>Write and test Helion code in the browser.</p>
</div>
<div class="card" style="cursor:pointer;" onclick="location.href='download.php'">
<h3>&#128241; Download APK</h3>
<p>Get the Android IDE for coding on the go.</p>
</div>
<div class="card" style="cursor:pointer;" onclick="location.href='../index.html#challenges'">
<h3>&#127942; Start Challenge</h3>
<p>Solve coding challenges and earn points.</p>
</div>
</div>
</div>
</section>
</body>
</html>
