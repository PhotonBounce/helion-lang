<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Download APK | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--accent-light:#33e0bb;--text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--warning:#f59e0b;--success:#10b981;
  --radius:10px;--shadow:0 4px 24px rgba(0,0,0,0.5);
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;display:flex;align-items:center;justify-content:center;}
.download-card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:40px;width:100%;max-width:480px;box-shadow:var(--shadow);text-align:center;}
.download-card h1 {font-size:1.8rem;font-weight:800;margin-bottom:8px;}
.download-card p {color:var(--text-secondary);margin-bottom:28px;}
.icon-display {width:120px;height:120px;margin:0 auto 24px;border-radius:24px;overflow:hidden;box-shadow:0 0 30px rgba(0,212,170,0.2);}
.icon-display img {width:100%;height:100%;object-fit:cover;}
.file-info {background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);padding:16px;margin-bottom:24px;text-align:left;}
.file-info-row {display:flex;justify-content:space-between;padding:8px 0;border-bottom:1px solid var(--border);font-size:0.9rem;}
.file-info-row:last-child {border-bottom:none;}
.file-info-label {color:var(--text-muted);}
.file-info-value {color:var(--text-primary);font-weight:600;}
.btn {display:inline-block;padding:14px 36px;border:none;border-radius:var(--radius);font-weight:700;font-size:1rem;cursor:pointer;transition:all .2s;text-decoration:none;}
.btn-primary {background:var(--accent);color:#000;}
.btn-primary:hover {background:var(--accent-light);transform:translateY(-2px);}
.btn:disabled {opacity:0.5;cursor:not-allowed;}
.lock-msg {background:rgba(245,158,11,0.1);border:1px solid rgba(245,158,11,0.3);color:var(--warning);padding:12px 16px;border-radius:var(--radius);margin-bottom:20px;font-size:0.9rem;}
.footer-links {margin-top:24px;display:flex;justify-content:center;gap:16px;}
.footer-links a {color:var(--text-muted);font-size:0.85rem;}
</style>
</head>
<body>
<?php
require_once __DIR__ . '/../api/config.php';
requireAuth();

$trialLeft = trialDaysLeft();
$isPremium = !empty($_SESSION['is_premium']);
$canDownload = $trialLeft > 0 || $isPremium;
?>

<div class="download-card">
<div class="icon-display">
<img src="../img/icon-512.png" alt="Helion App Icon">
</div>
<h1>Helion Android App</h1>
<p>Download the official Helion IDE for Android.</p>

<div class="file-info">
<div class="file-info-row"><span class="file-info-label">Version</span><span class="file-info-value">0.1.0-alpha</span></div>
<div class="file-info-row"><span class="file-info-label">Size</span><span class="file-info-value">~23 MB</span></div>
<div class="file-info-row"><span class="file-info-label">Requires</span><span class="file-info-value">Android 7.0+</span></div>
<div class="file-info-row"><span class="file-info-label">License</span><span class="file-info-value">Apache 2.0 / MIT</span></div>
</div>

<?php if (!$canDownload): ?>
<div class="lock-msg">
&#128274; APK download requires an active trial or premium subscription.<br>
Your trial has expired. <a href="register.php">Create a new account</a> for another 7-day trial.
</div>
<button class="btn btn-primary" disabled>Download Locked</button>
<?php else: ?>
<a href="https://photon-bounce.com/helion-lang/helion-app.zip" class="btn btn-primary" download>&#128229; Download APK</a>
<?php if ($trialLeft > 0): ?>
<p style="color:var(--text-muted);font-size:0.8rem;margin-top:12px;">Trial access: <?php echo $trialLeft; ?> days remaining</p>
<?php endif; ?>
<?php endif; ?>

<div class="footer-links">
<a href="dashboard.php">Dashboard</a>
<a href="../index.html">Emulator</a>
<a href="../api/auth.php?action=logout">Logout</a>
</div>
</div>
</body>
</html>
