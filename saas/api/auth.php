<?php
require_once __DIR__ . '/../api/config.php';

$action = $_POST['action'] ?? $_GET['action'] ?? '';

if ($action === 'register') {
    $email = filter_var(trim($_POST['email'] ?? ''), FILTER_SANITIZE_EMAIL);
    $username = preg_replace('/[^a-zA-Z0-9_]/', '', trim($_POST['username'] ?? ''));
    $password = $_POST['password'] ?? '';
    
    if (!$email || !$username || strlen($password) < 6) {
        $_SESSION['error'] = 'Please fill all fields. Password must be 6+ characters.';
        header('Location: ../pages/register.php');
        exit;
    }
    
    if (findUser('email', $email) || findUser('username', $username)) {
        $_SESSION['error'] = 'Email or username already exists.';
        header('Location: ../pages/register.php');
        exit;
    }
    
    $userId = createUser($email, $username, $password);
    
    $_SESSION['success'] = 'Account created! Your 7-day free trial starts now.';
    header('Location: ../pages/login.php');
    exit;
}

if ($action === 'login') {
    $username = trim($_POST['username'] ?? '');
    $password = $_POST['password'] ?? '';
    
    $user = findUser('username', $username);
    if (!$user) $user = findUser('email', $username);
    
    if ($user && password_verify($password, $user['password_hash'])) {
        $_SESSION['user_id'] = $user['id'];
        $_SESSION['username'] = $user['username'];
        $_SESSION['email'] = $user['email'];
        $_SESSION['is_admin'] = $user['is_admin'] ?? 0;
        $_SESSION['is_premium'] = $user['is_premium'] ?? 0;
        $_SESSION['trial_ends_at'] = $user['trial_ends_at'] ?? 0;
        
        updateUser($user['id'], [
            'last_login' => time(),
            'login_count' => ($user['login_count'] ?? 0) + 1
        ]);
        
        logEvent('login', $user['id']);
        
        header('Location: ../pages/dashboard.php');
        exit;
    } else {
        $_SESSION['error'] = 'Invalid username or password.';
        header('Location: ../pages/login.php');
        exit;
    }
}

if ($action === 'logout') {
    session_destroy();
    header('Location: ../pages/login.php');
    exit;
}

if ($action === 'save_snippet') {
    requireAuth();
    echo json_encode(['success' => true]);
    exit;
}

if ($action === 'get_snippets') {
    requireAuth();
    echo json_encode([]);
    exit;
}
