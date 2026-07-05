<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Admin | Helion Studio</title>
<style>
:root {
  --bg-primary:#0a0f1a;--bg-secondary:#111827;--bg-card:#1a2332;--bg-hover:#1e293b;
  --accent:#00d4aa;--text-primary:#e2e8f0;--text-secondary:#94a3b8;--text-muted:#64748b;
  --border:#1e3a5f;--error:#ef4444;--success:#10b981;
  --radius:10px;
}
* {margin:0;padding:0;box-sizing:border-box;}
body {font-family:system-ui,-apple-system,sans-serif;background:var(--bg-primary);color:var(--text-primary);min-height:100vh;}
.container {max-width:1200px;margin:0 auto;padding:0 24px;}
header {background:var(--bg-secondary);border-bottom:1px solid var(--border);padding:16px 0;}
nav {display:flex;align-items:center;justify-content:space-between;}
.logo {font-size:1.3rem;font-weight:800;color:var(--text-primary);}
.logo span {color:var(--accent);}
.section {padding:40px 0;}
.section-title {font-size:1.8rem;font-weight:800;margin-bottom:24px;}
.stats-grid {display:grid;grid-template-columns:repeat(4,1fr);gap:16px;margin-bottom:40px;}
@media(max-width:768px){.stats-grid {grid-template-columns:repeat(2,1fr);}}
.stat-card {background:var(--bg-card);border:1px solid var(--border);border-radius:var(--radius);padding:20px;text-align:center;}
.stat-value {font-size:2rem;font-weight:800;color:var(--accent);}
.stat-label {color:var(--text-secondary);font-size:0.85rem;margin-top:4px;}
table {width:100%;border-collapse:collapse;font-size:0.9rem;}
th {text-align:left;padding:12px 16px;background:var(--bg-secondary);color:var(--text-muted);font-size:0.8rem;text-transform:uppercase;letter-spacing:0.05em;}
td {padding:12px 16px;border-bottom:1px solid var(--border);color:var(--text-secondary);}
tr:hover td {background:var(--bg-hover);}
.badge {display:inline-block;padding:3px 10px;border-radius:20px;font-size:0.75rem;font-weight:700;}
.badge-trial {background:rgba(0,212,170,0.1);color:var(--accent);border:1px solid rgba(0,212,170,0.3);}
.badge-premium {background:rgba(16,185,129,0.1);color:var(--success);border:1px solid rgba(16,185,129,0.3);}
.badge-free {background:rgba(245,158,11,0.1);color:var(--warning);border:1px solid rgba(245,158,11,0.3);}
.badge-admin {background:rgba(139,92,246,0.1);color:#8b5cf6;border:1px solid rgba(139,92,246,0.3);}
</style>
</head>
<body>
<?php
require_once __DIR__ . '/../api/config.php';
requireAdmin();

$users = getAllUsers();
$totalUsers = count($users);
$trialUsers = count(array_filter($users, fn($u) => ($u['trial_ends_at'] ?? 0) > time()));
$premiumUsers = count(array_filter($users, fn($u) => !empty($u['is_premium'])));
?>

<header>
<div class="container">
<nav>
<div class="logo">Helion <span>Studio</span> <span style="font-size:0.8rem;color:var(--text-muted);font-weight:400;">Admin</span></div>
<div>
<a href="dashboard.php" style="color:var(--text-secondary);font-size:0.9rem;margin-right:20px;">Dashboard</a>
<a href="../api/auth.php?action=logout" style="color:var(--text-secondary);font-size:0.9rem;">Logout</a>
</div>
</nav>
</div>
</header>

<section class="section">
<div class="container">
<h1 class="section-title">Admin Panel</h1>

<div class="stats-grid">
<div class="stat-card">
<div class="stat-value"><?php echo $totalUsers; ?></div>
<div class="stat-label">Total Users</div>
</div>
<div class="stat-card">
<div class="stat-value"><?php echo $trialUsers; ?></div>
<div class="stat-label">Active Trials</div>
</div>
<div class="stat-card">
<div class="stat-value"><?php echo $premiumUsers; ?></div>
<div class="stat-label">Premium Users</div>
</div>
<div class="stat-card">
<div class="stat-value">0</div>
<div class="stat-label">Code Snippets</div>
</div>
</div>

<h2 style="margin-bottom:16px;font-size:1.2rem;">All Users</h2>
<table>
<thead>
<tr>
<th>ID</th>
<th>Username</th>
<th>Email</th>
<th>Status</th>
<th>Trial Ends</th>
<th>Logins</th>
<th>Created</th>
</tr>
</thead>
<tbody>
<?php foreach ($users as $u): ?>
<tr>
<td><?php echo $u['id']; ?></td>
<td><?php echo sanitize($u['username']); ?></td>
<td><?php echo sanitize($u['email']); ?></td>
<td>
<?php if (!empty($u['is_admin'])): ?>
<span class="badge badge-admin">Admin</span>
<?php elseif (!empty($u['is_premium'])): ?>
<span class="badge badge-premium">Premium</span>
<?php elseif (($u['trial_ends_at'] ?? 0) > time()): ?>
<span class="badge badge-trial">Trial</span>
<?php else: ?>
<span class="badge badge-free">Free</span>
<?php endif; ?>
</td>
<td><?php echo !empty($u['trial_ends_at']) ? date('Y-m-d', $u['trial_ends_at']) : 'N/A'; ?></td>
<td><?php echo $u['login_count'] ?? 0; ?></td>
<td><?php echo !empty($u['created_at']) ? date('Y-m-d', $u['created_at']) : 'N/A'; ?></td>
</tr>
<?php endforeach; ?>
</tbody>
</table>
</div>
</section>
</body>
</html>
