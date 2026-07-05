<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Register | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--accent-light:#33e0bb;--text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--success:#10b981;
  --radius:10px;--shadow:0 4px 24px rgba(0,0,0,0.5);
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;display:flex;align-items:center;justify-content:center;}
.auth-card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:40px;width:100%;max-width:420px;box-shadow:var(--shadow);}
.auth-card h1 {font-size:1.8rem;font-weight:800;margin-bottom:8px;text-align:center;}
.auth-card p {color:var(--text-secondary);text-align:center;margin-bottom:28px;font-size:0.95rem;}
.form-group {margin-bottom:18px;}
.form-group label {display:block;font-size:0.85rem;font-weight:600;color:var(--text-secondary);margin-bottom:6px;}
.form-group input {width:100%;padding:12px 16px;background:var(--bg-secondary);border:1px solid var(--border);border-radius:var(--radius);color:var(--text-primary);font-size:1rem;outline:none;transition:all .2s;}
.form-group input:focus {border-color:var(--accent);box-shadow:0 0 0 3px rgba(0,212,170,0.1);}
.btn {width:100%;padding:14px;border:none;border-radius:var(--radius);font-weight:700;font-size:1rem;cursor:pointer;transition:all .2s;}
.btn-primary {background:var(--accent);color:#000;}
.btn-primary:hover {background:var(--accent-light);transform:translateY(-2px);}
.alert {padding:12px 16px;border-radius:var(--radius);margin-bottom:20px;font-size:0.9rem;}
.alert-error {background:rgba(239,68,68,0.1);border:1px solid rgba(239,68,68,0.3);color:var(--error);}
.alert-success {background:rgba(16,185,129,0.1);border:1px solid rgba(16,185,129,0.3);color:var(--success);}
.auth-footer {text-align:center;margin-top:24px;color:var(--text-muted);font-size:0.9rem;}
.auth-footer a {color:var(--accent);}
.trial-banner {background:linear-gradient(135deg,rgba(0,212,170,0.15),rgba(0,168,132,0.1));border:1px solid rgba(0,212,170,0.3);border-radius:var(--radius);padding:16px;margin-bottom:24px;text-align:center;}
.trial-banner h3 {color:var(--accent);font-size:1rem;margin-bottom:4px;}
.trial-banner p {color:var(--text-secondary);font-size:0.85rem;margin:0;}
.feature-list {list-style:none;margin:16px 0;}
.feature-list li {color:var(--text-secondary);font-size:0.85rem;padding:6px 0;display:flex;align-items:center;gap:8px;}
.feature-list li::before {content:"&#10003;";color:var(--accent);font-weight:700;}
</style>
</head>
<body>
<div class="auth-card">
<div class="trial-banner">
<h3>&#127775; 7-Day Free Trial</h3>
<p>Full access to all features. No credit card required.</p>
<ul class="feature-list">
<li>Live Helion Emulator</li>
<li>Language Arena Benchmarks</li>
<li>Code Challenges & Leaderboard</li>
<li>Save unlimited snippets</li>
<li>Android APK download</li>
</ul>
</div>
<h1>Create Account</h1>
<p>Start your free trial today</p>

<?php session_start(); if (!empty($_SESSION['error'])): ?>
<div class="alert alert-error"><?php echo htmlspecialchars($_SESSION['error']); unset($_SESSION['error']); ?></div>
<?php endif; ?>

<form action="../api/auth.php" method="POST">
<input type="hidden" name="action" value="register">
<div class="form-group">
<label>Username</label>
<input type="text" name="username" required pattern="[a-zA-Z0-9_]+" title="Letters, numbers, underscores only">
</div>
<div class="form-group">
<label>Email</label>
<input type="email" name="email" required>
</div>
<div class="form-group">
<label>Password</label>
<input type="password" name="password" required minlength="6">
</div>
<button type="submit" class="btn btn-primary">Create Account & Start Trial</button>
</form>

<div class="auth-footer">
Already have an account? <a href="login.php">Sign in</a>
</div>
</div>
</body>
</html>
