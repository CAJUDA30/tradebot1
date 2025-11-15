import React, { useState, useEffect } from 'react';
import dynamic from 'next/dynamic';
import {
  Box,
  Drawer,
  AppBar,
  Toolbar,
  Typography,
  List,
  ListItem,
  ListItemIcon,
  ListItemText,
  ListItemButton,
  IconButton,
  Badge,
  Divider,
  Avatar,
  Chip,
} from '@mui/material';
import {
  Menu as MenuIcon,
  Dashboard,
  Settings,
  BugReport,
  Terminal,
  Speed,
  Warning,
  Notifications,
  DarkMode,
  LightMode,
  Psychology,
  Gavel,
  TrendingUp,
  AccountBalance,
  ShowChart,
} from '@mui/icons-material';

// Import pages with no SSR to avoid hydration issues
const DashboardPage = dynamic(() => import('./dashboard'), { ssr: false });
const WalletPage = dynamic(() => import('./wallet'), { ssr: false });
const SignalsPage = dynamic(() => import('./signals'), { ssr: false });
const VerificationPage = dynamic(() => import('./verification'), { ssr: false });

const drawerWidth = 280;

interface MenuItem {
  id: string;
  label: string;
  icon: React.ReactElement;
  description: string;
  badge?: number;
}

export default function Home({ darkMode, setDarkMode }: { darkMode: boolean; setDarkMode: (value: boolean) => void }) {
  const [drawerOpen, setDrawerOpen] = useState(true);
  const [currentView, setCurrentView] = useState('dashboard');
  const [systemStatus, setSystemStatus] = useState({
    connected: false,
    uptime: 0,
    version: '2.0.0',
  });
  const [notifications, setNotifications] = useState<any[]>([]);
  const [issues, setIssues] = useState(0);

  const menuItems: MenuItem[] = [
    {
      id: 'dashboard',
      label: 'Trading Dashboard',
      icon: <Dashboard />,
      description: 'Real-time trading overview',
    },
    {
      id: 'wallet',
      label: 'Wallet & Trading',
      icon: <AccountBalance />,
      description: 'Balance & quick execution',
    },
    {
      id: 'signals',
      label: 'Trading Signals',
      icon: <ShowChart />,
      description: 'AI-generated signals',
    },
    {
      id: 'verification',
      label: 'Verification Logs',
      icon: <Gavel />,
      description: '8-layer consensus tracking',
    },
    {
      id: 'sentiment',
      label: 'Sentiment Analysis',
      icon: <Psychology />,
      description: 'Social media sentiment (Layer 8)',
    },
    {
      id: 'performance',
      label: 'Performance',
      icon: <Speed />,
      description: 'System performance metrics',
    },
    {
      id: 'settings',
      label: 'Settings',
      icon: <Settings />,
      description: 'Configure bot parameters',
    },
    {
      id: 'debug',
      label: 'Debug Console',
      icon: <Terminal />,
      description: 'Real-time debug output',
    },
    {
      id: 'logs',
      label: 'System Logs',
      icon: <BugReport />,
      description: 'Historical log viewer',
    },
    {
      id: 'issues',
      label: 'Issue Detection',
      icon: <Warning />,
      description: 'Automatic issue detection',
      badge: issues,
    },
  ];

  useEffect(() => {
    // Simulate connection status
    const timer = setTimeout(() => {
      setSystemStatus({ ...systemStatus, connected: true });
    }, 1000);

    return () => clearTimeout(timer);
  }, []);

  const renderContent = () => {
    // Render the appropriate component based on current view
    switch (currentView) {
      case 'dashboard':
        return <DashboardPage />;
      case 'wallet':
        return <WalletPage />;
      case 'signals':
        return <SignalsPage />;
      case 'verification':
        return <VerificationPage />;
      default:
        break;
    }
    
    return (
      <Box sx={{ p: 3 }}>
        <Typography variant="h4" gutterBottom>
          {menuItems.find(item => item.id === currentView)?.label || 'Dashboard'}
        </Typography>
        
        <Box sx={{ mt: 4, p: 3, bgcolor: 'background.paper', borderRadius: 2 }}>
          <Typography variant="h6" gutterBottom>
            🚀 Ultimate KuCoin Trading Bot v2.0
          </Typography>
          <Typography variant="body1" paragraph>
            Welcome to the 8-Layer AI Consensus Trading Bot with Social Sentiment Analysis
          </Typography>
          
          <Box sx={{ mt: 3 }}>
            <Typography variant="subtitle1" gutterBottom>
              System Features:
            </Typography>
            <List>
              <ListItem>
                <ListItemText 
                  primary="✅ 8-Layer AI Consensus System" 
                  secondary="7 technical layers + 1 social sentiment layer"
                />
              </ListItem>
              <ListItem>
                <ListItemText 
                  primary="✅ Triple Redundancy" 
                  secondary="99.99% uptime with automatic failover"
                />
              </ListItem>
              <ListItem>
                <ListItemText 
                  primary="✅ Social Sentiment Analysis" 
                  secondary="Twitter, Telegram, and Grok AI integration"
                />
              </ListItem>
              <ListItem>
                <ListItemText 
                  primary="✅ Ultra-Low Latency" 
                  secondary="<3ms decision-to-execution"
                />
              </ListItem>
              <ListItem>
                <ListItemText 
                  primary="✅ Comprehensive Risk Management" 
                  secondary="Multi-layer risk control and position sizing"
                />
              </ListItem>
            </List>
          </Box>

          <Box sx={{ mt: 3, p: 2, bgcolor: 'action.hover', borderRadius: 1 }}>
            <Typography variant="subtitle2" gutterBottom>
              Performance Targets:
            </Typography>
            <Typography variant="body2">
              • Daily Trades: 100-200 short positions<br />
              • Daily Profit: $1,000-2,000 USD<br />
              • Win Rate: 85-90%<br />
              • System Uptime: 99.99%<br />
              • Consensus Threshold: 85%
            </Typography>
          </Box>
          
          <Box sx={{ mt: 3, p: 2, bgcolor: 'warning.light', color: 'warning.contrastText', borderRadius: 1 }}>
            <Typography variant="body2">
              💡 This section is coming soon. Click "Trading Dashboard" in the sidebar to view the full live dashboard!
            </Typography>
          </Box>
        </Box>
      </Box>
    );
  };

  return (
    <Box sx={{ display: 'flex' }}>
      <AppBar position="fixed" sx={{ zIndex: (theme) => theme.zIndex.drawer + 1 }}>
        <Toolbar>
          <IconButton
            color="inherit"
            edge="start"
            onClick={() => setDrawerOpen(!drawerOpen)}
            sx={{ mr: 2 }}
          >
            <MenuIcon />
          </IconButton>
          <TrendingUp sx={{ mr: 1 }} />
          <Typography variant="h6" noWrap component="div" sx={{ flexGrow: 1 }}>
            KuCoin Ultimate Trading Bot v2.0
          </Typography>

          <Chip
            label={systemStatus.connected ? 'Connected' : 'Disconnected'}
            color={systemStatus.connected ? 'success' : 'error'}
            size="small"
            sx={{ mr: 2 }}
          />

          <IconButton color="inherit" onClick={() => setDarkMode(!darkMode)}>
            {darkMode ? <LightMode /> : <DarkMode />}
          </IconButton>

          <IconButton color="inherit">
            <Badge badgeContent={notifications.length} color="error">
              <Notifications />
            </Badge>
          </IconButton>
        </Toolbar>
      </AppBar>

      <Drawer
        variant="persistent"
        anchor="left"
        open={drawerOpen}
        sx={{
          width: drawerOpen ? drawerWidth : 0,
          flexShrink: 0,
          '& .MuiDrawer-paper': {
            width: drawerWidth,
            boxSizing: 'border-box',
          },
        }}
      >
        <Toolbar />
        <Box sx={{ overflow: 'auto' }}>
          <Box sx={{ p: 2, textAlign: 'center' }}>
            <Avatar
              sx={{
                width: 80,
                height: 80,
                margin: '0 auto',
                bgcolor: 'primary.main',
              }}
            >
              <Speed fontSize="large" />
            </Avatar>
            <Typography variant="subtitle1" sx={{ mt: 1 }}>
              8-Layer AI System
            </Typography>
            <Typography variant="caption" color="text.secondary">
              Triple Redundant • 99.99% Uptime
            </Typography>
          </Box>

          <Divider />

          <List>
            {menuItems.map((item) => (
              <ListItem key={item.id} disablePadding>
                <ListItemButton
                  selected={currentView === item.id}
                  onClick={() => setCurrentView(item.id)}
                >
                  <ListItemIcon>
                    {item.badge ? (
                      <Badge badgeContent={item.badge} color="error">
                        {item.icon}
                      </Badge>
                    ) : (
                      item.icon
                    )}
                  </ListItemIcon>
                  <Box>
                    <ListItemText primary={item.label} />
                    <Typography variant="caption" color="text.secondary">
                      {item.description}
                    </Typography>
                  </Box>
                </ListItemButton>
              </ListItem>
            ))}
          </List>
        </Box>
      </Drawer>

      <Box
        component="main"
        sx={{
          flexGrow: 1,
          p: 3,
          width: `calc(100% - ${drawerOpen ? drawerWidth : 0}px)`,
          marginLeft: drawerOpen ? 0 : `-${drawerWidth}px`,
          transition: (theme) =>
            theme.transitions.create(['margin', 'width'], {
              easing: theme.transitions.easing.sharp,
              duration: theme.transitions.duration.leavingScreen,
            }),
        }}
      >
        <Toolbar />
        {renderContent()}
      </Box>
    </Box>
  );
}

