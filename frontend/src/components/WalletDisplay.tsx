import React, { useState, useEffect } from 'react';
import {
  Card,
  CardContent,
  Typography,
  Box,
  Grid,
  Chip,
  Button,
  LinearProgress,
  Table,
  TableBody,
  TableCell,
  TableContainer,
  TableHead,
  TableRow,
  Paper,
  IconButton,
  Tooltip,
} from '@mui/material';
import {
  AccountBalance,
  Refresh,
  TrendingUp,
  TrendingDown,
  Wallet as WalletIcon,
} from '@mui/icons-material';
import apiService from '../services/ApiService';

interface WalletBalance {
  address: string;
  total_balance: number;
  available_balance: number;
  in_orders: number;
  assets: AssetBalance[];
  total_value_usdt: number;
}

interface AssetBalance {
  symbol: string;
  free: number;
  locked: number;
  value_usdt: number;
}

export const WalletDisplay: React.FC = () => {
  const [wallet, setWallet] = useState<WalletBalance | null>(null);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadWallet();
    const interval = setInterval(loadWallet, 10000); // Update every 10 seconds
    
    return () => clearInterval(interval);
  }, []);

  const loadWallet = async () => {
    try {
      // ✅ REAL API CALL - No more mock data!
      const walletData = await apiService.getWalletBalance();
      setWallet(walletData);
      setLoading(false);
      console.log('✅ Wallet data loaded from real API:', walletData);
    } catch (error) {
      console.error('❌ Error loading wallet:', error);
      setLoading(false);
    }
  };

  const utilizationPercent = wallet 
    ? (wallet.in_orders / wallet.total_balance) * 100 
    : 0;

  return (
    <Card>
      <CardContent>
        <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', mb: 3 }}>
          <Box sx={{ display: 'flex', alignItems: 'center', gap: 2 }}>
            <WalletIcon sx={{ fontSize: 40, color: 'primary.main' }} />
            <Box>
              <Typography variant="h5" sx={{ fontWeight: 700 }}>
                Wallet Balance
              </Typography>
              <Typography variant="caption" color="text.secondary">
                {wallet?.address}
              </Typography>
            </Box>
          </Box>
          <IconButton onClick={loadWallet}>
            <Refresh />
          </IconButton>
        </Box>

        {loading ? (
          <LinearProgress />
        ) : (
          <>
            {/* Summary Cards */}
            <Grid container spacing={2} sx={{ mb: 3 }}>
              <Grid item xs={12} md={4}>
                <Box sx={{ 
                  p: 2, 
                  bgcolor: 'success.main', 
                  color: 'white', 
                  borderRadius: 2 
                }}>
                  <Typography variant="caption">Total Balance</Typography>
                  <Typography variant="h4" sx={{ fontWeight: 700 }}>
                    ${wallet?.total_balance.toLocaleString()}
                  </Typography>
                </Box>
              </Grid>
              <Grid item xs={12} md={4}>
                <Box sx={{ 
                  p: 2, 
                  bgcolor: 'info.main', 
                  color: 'white', 
                  borderRadius: 2 
                }}>
                  <Typography variant="caption">Available</Typography>
                  <Typography variant="h4" sx={{ fontWeight: 700 }}>
                    ${wallet?.available_balance.toLocaleString()}
                  </Typography>
                </Box>
              </Grid>
              <Grid item xs={12} md={4}>
                <Box sx={{ 
                  p: 2, 
                  bgcolor: 'warning.main', 
                  color: 'white', 
                  borderRadius: 2 
                }}>
                  <Typography variant="caption">In Orders</Typography>
                  <Typography variant="h4" sx={{ fontWeight: 700 }}>
                    ${wallet?.in_orders.toLocaleString()}
                  </Typography>
                </Box>
              </Grid>
            </Grid>

            {/* Utilization */}
            <Box sx={{ mb: 3 }}>
              <Box sx={{ display: 'flex', justifyContent: 'space-between', mb: 1 }}>
                <Typography variant="body2">Capital Utilization</Typography>
                <Typography variant="body2" sx={{ fontWeight: 700 }}>
                  {utilizationPercent.toFixed(1)}%
                </Typography>
              </Box>
              <LinearProgress 
                variant="determinate" 
                value={utilizationPercent} 
                sx={{ height: 8, borderRadius: 1 }}
              />
            </Box>

            {/* Assets Table */}
            <TableContainer component={Paper} variant="outlined">
              <Table size="small">
                <TableHead>
                  <TableRow>
                    <TableCell><strong>Asset</strong></TableCell>
                    <TableCell align="right"><strong>Free</strong></TableCell>
                    <TableCell align="right"><strong>Locked</strong></TableCell>
                    <TableCell align="right"><strong>Value (USDT)</strong></TableCell>
                  </TableRow>
                </TableHead>
                <TableBody>
                  {wallet?.assets.map((asset) => (
                    <TableRow key={asset.symbol}>
                      <TableCell>
                        <Chip label={asset.symbol} size="small" color="primary" />
                      </TableCell>
                      <TableCell align="right">{asset.free.toFixed(4)}</TableCell>
                      <TableCell align="right">{asset.locked.toFixed(4)}</TableCell>
                      <TableCell align="right">
                        <strong>${asset.value_usdt.toLocaleString()}</strong>
                      </TableCell>
                    </TableRow>
                  ))}
                </TableBody>
              </Table>
            </TableContainer>
          </>
        )}
      </CardContent>
    </Card>
  );
};

