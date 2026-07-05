<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Login | Helion Studio</title>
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
.trial-badge {display:inline-block;background:rgba(0,212,170,0.1);border:1px solid rgba(0,212,170,0.3);color:var(--accent);padding:4px 14px;border-radius:100px;font-size:0.8rem;font-weight:600;margin-bottom:20px;text-align:center;width:100%;}
</style>
</head>
<body>
<div class="auth-card">
<div class="trial-badge">&#9889; 7-Day Free Trial Included</div>
<h1>Welcome Back</h1>
<p>Sign in to your Helion Studio account</p>

<?php session_start(); if (!empty($_SESSION['error'])): ?>
<div class="alert alert-error"><?php echo htmlspecialchars($_SESSION['error']); unset($_SESSION['error']); ?></div>
<?php endif; ?>
<?php if (!empty($_SESSION['success'])): ?>
<div class="alert alert-success"><?php echo htmlspecialchars($_SESSION['success']); unset($_SESSION['success']); ?></div>
<?php endif; ?>

<form action="../api/auth.php" method="POST">
<input type="hidden" name="action" value="login">
<div class="form-group">
<label>Username or Email</label>
<input type="text" name="username" required autofocus>
</div>
<div class="form-group">
<label>Password</label>
<input type="password" name="password" required>
</div>
<button type="submit" class="btn btn-primary">Sign In</button>
</form>

<div class="auth-footer">
Don't have an account? <a href="register.php">Start your free trial</a>
</div>
</div>
</body>
</html>
