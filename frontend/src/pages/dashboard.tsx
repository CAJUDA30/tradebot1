import React, { useState, useEffect } from 'react';
import {
  Box,
  Grid,
  Card,
  CardContent,
  Typography,
  Button,
  IconButton,
  Skeleton,
  Chip,
} from '@mui/material';
import {
  PlayArrow,
  Stop,
  Refresh,
  TrendingUp,
  TrendingDown,
  AccountBalance,
  Speed,
  ShowChart,
  Assessment,
} from '@mui/icons-material';
import apiService from '../services/ApiService';

export default function Dashboard() {
  const [stats, setStats] = useState<any>(null);
  const [positions, setPositions] = useState<any[]>([]);
  const [consensus, setConsensus] = useState<any>(null);
  const [loading, setLoading] = useState(true);
  const [isTrading, setIsTrading] = useState(false);

  useEffect(() => {
    let isSubscribed = true;
    let unsubscribeStats: (() => void) | null = null;
    let unsubscribePositions: (() => void) | null = null;
    let unsubscribeConsensus: (() => void) | null = null;
    
    // Initialize connections and data
    const initialize = async () => {
      // Connect to WebSocket channels (only if not already connected)
      await apiService.connectWebSockets();
      
      if (!isSubscribed) return; // Stop if already unmounted
      
      // Load initial data
      loadDashboardData();
      
      // Subscribe to real-time updates AFTER connection is established
      unsubscribeStats = apiService.subscribe('live:message', (data) => {
        if (!isSubscribed) return;
        
        if (data.type === 'stats_update' && data.data) {
          console.log('📊 Stats update:', data.data);
          setStats(data.data);
        }
      });
      
      unsubscribePositions = apiService.subscribe('trades:message', (data) => {
        if (!isSubscribed) return;
        
        if (data.type === 'position_update') {
          console.log('💼 Position update:', data.data);
          // Handle position updates
          if (Array.isArray(data.data)) {
            setPositions(data.data);
          } else if (data.data) {
            setPositions(prev => {
              const index = prev.findIndex(p => p.id === data.data.id);
              if (index !== -1) {
                const updated = [...prev];
                updated[index] = data.data;
                return updated;
              }
              return [data.data, ...prev];
            });
          }
        }
      });
      
      unsubscribeConsensus = apiService.subscribe('consensus:message', (data) => {
        if (!isSubscribed) return;
        
        if (data.type === 'consensus_update' && data.data?.layers) {
          console.log('🧠 Consensus update:', data.data);
          setConsensus(data.data);
        }
      });
    };
    
    initialize();
    
    // Refresh data every 10 seconds
    const interval = setInterval(() => {
      if (isSubscribed) {
        loadDashboardData();
      }
    }, 10000);
    
    // Cleanup function - ONLY unsubscribe, don't disconnect WebSockets
    return () => {
      isSubscribed = false;
      
      // Unsubscribe from all events
      if (unsubscribeStats) unsubscribeStats();
      if (unsubscribePositions) unsubscribePositions();
      if (unsubscribeConsensus) unsubscribeConsensus();
      
      // Clear interval
      clearInterval(interval);
      
      // DON'T disconnect WebSockets - let them persist for other components
      // apiService.disconnectWebSockets(); // Removed this line
      
      console.log('[Dashboard] 🛑 Cleanup complete (subscriptions removed, connections kept alive)');
    };
  }, []);

  const loadDashboardData = async () => {
    try {
      console.log('🔄 Loading dashboard data...');
      
      // Fetch all data in parallel
      const [statsData, positionsData, consensusData, tradingStatus] = await Promise.all([
        apiService.getStats(),
        apiService.getPositions(),
        apiService.getCurrentConsensus(),
        apiService.getTradingStatus(),
      ]);
      
      setStats(statsData);
      // Ensure positions is always an array
      setPositions(Array.isArray(positionsData) ? positionsData : []);
      setConsensus(consensusData);
      setIsTrading(tradingStatus.is_trading);
      setLoading(false);
      
      console.log('✅ Dashboard data loaded', {
        positions: Array.isArray(positionsData) ? positionsData.length : 0,
        consensus: consensusData?.overall_consensus
      });
    } catch (error) {
      console.error('❌ Error loading dashboard data:', error);
      setLoading(false);
    }
  };

  const handleStartTrading = async () => {
    try {
      const result = await apiService.startTrading();
      if (result.success) {
        setIsTrading(true);
        await loadDashboardData();
      }
    } catch (error) {
      console.error('Failed to start trading:', error);
    }
  };

  const handleStopTrading = async () => {
    try {
      const result = await apiService.stopTrading();
      if (result.success) {
        setIsTrading(false);
        await loadDashboardData();
      }
    } catch (error) {
      console.error('Failed to stop trading:', error);
    }
  };

  const StatCard = ({ title, value, change, icon, color }: any) => (
    <Card sx={{ 
      height: '100%',
      background: `linear-gradient(135deg, ${color}15 0%, ${color}05 100%)`,
      borderLeft: `4px solid ${color}`,
    }}>
      <CardContent>
        <Box sx={{ display: 'flex', justifyContent: 'space-between', mb: 2 }}>
          <Box>
            <Typography color="text.secondary" variant="caption" sx={{ fontWeight: 600 }}>
              {title}
            </Typography>
            <Typography variant="h4" sx={{ fontWeight: 700, mt: 0.5 }}>
              {loading ? <Skeleton width={100} /> : value}
            </Typography>
          </Box>
          <Box sx={{
            display: 'flex',
            alignItems: 'center',
            justifyContent: 'center',
            width: 48,
            height: 48,
            borderRadius: '12px',
            bgcolor: `${color}20`,
            color: color,
          }}>
            {icon}
          </Box>
        </Box>
        {change !== undefined && (
          <Box sx={{ display: 'flex', alignItems: 'center', gap: 0.5 }}>
            {change > 0 ? <TrendingUp color="success" fontSize="small" /> : <TrendingDown color="error" fontSize="small" />}
            <Typography variant="caption" color={change > 0 ? 'success.main' : 'error.main'} sx={{ fontWeight: 600 }}>
              {Math.abs(change).toFixed(2)}%
            </Typography>
          </Box>
        )}
      </CardContent>
    </Card>
  );

  return (
    <Box sx={{ p: 3 }}>
      {/* Header */}
      <Box sx={{ mb: 3 }}>
        <Grid container alignItems="center" justifyContent="space-between">
          <Grid item>
            <Typography variant="h4" sx={{ fontWeight: 700 }}>
              Trading Dashboard
            </Typography>
            <Typography variant="body2" color="text.secondary">
              8-Layer AI Consensus Trading System
            </Typography>
          </Grid>
          <Grid item>
            <Box sx={{ display: 'flex', gap: 2 }}>
              <Button
                variant="contained"
                startIcon={isTrading ? <Stop /> : <PlayArrow />}
                color={isTrading ? 'error' : 'success'}
                onClick={isTrading ? handleStopTrading : handleStartTrading}
                disabled={loading}
                sx={{ fontWeight: 600 }}
              >
                {isTrading ? 'Stop Trading' : 'Start Trading'}
              </Button>
              <IconButton onClick={loadDashboardData}>
                <Refresh />
              </IconButton>
            </Box>
          </Grid>
        </Grid>
      </Box>

      {/* Stats Cards */}
      <Grid container spacing={3} sx={{ mb: 3 }}>
        <Grid item xs={12} sm={6} md={3}>
          <StatCard
            title="Daily P&L"
            value={`$${stats?.daily_pnl?.toFixed(2) || '0.00'}`}
            change={stats?.daily_pnl_change}
            icon={<AccountBalance />}
            color="#4CAF50"
          />
        </Grid>
        <Grid item xs={12} sm={6} md={3}>
          <StatCard
            title="Win Rate"
            value={`${stats?.win_rate?.toFixed(1) || '0.0'}%`}
            change={stats?.win_rate_change}
            icon={<Assessment />}
            color="#00D4FF"
          />
        </Grid>
        <Grid item xs={12} sm={6} md={3}>
          <StatCard
            title="Active Positions"
            value={`${stats?.active_positions || 0}/${stats?.max_positions || 20}`}
            icon={<ShowChart />}
            color="#FFA726"
          />
        </Grid>
        <Grid item xs={12} sm={6} md={3}>
          <StatCard
            title="System Health"
            value={`${stats?.system_health?.toFixed(1) || 0}%`}
            icon={<Speed />}
            color="#FF6B6B"
          />
        </Grid>
      </Grid>

      {/* 8-Layer Consensus */}
      <Grid container spacing={3} sx={{ mb: 3 }}>
        <Grid item xs={12}>
          <Card>
            <CardContent>
              <Typography variant="h6" sx={{ fontWeight: 600, mb: 2 }}>
                8-Layer AI Consensus
              </Typography>
              {loading || !consensus ? (
                <Box>
                  <Skeleton variant="rectangular" height={60} sx={{ mb: 1 }} />
                  <Skeleton variant="rectangular" height={60} sx={{ mb: 1 }} />
                  <Skeleton variant="rectangular" height={60} />
                </Box>
              ) : (
                <Box>
                  <Box sx={{ mb: 2, display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                    <Box>
                      <Typography variant="h3" sx={{ fontWeight: 700, color: 'primary.main' }}>
                        {(consensus.overall_consensus * 100).toFixed(0)}%
                      </Typography>
                      <Typography variant="caption" color="text.secondary">
                        Overall Consensus
                      </Typography>
                    </Box>
                    <Chip 
                      label={consensus.decision} 
                      color={consensus.decision === 'SHORT' ? 'error' : 'success'}
                      sx={{ fontWeight: 700, fontSize: '1.1rem', px: 2, py: 3 }}
                    />
                  </Box>
                  
                  <Grid container spacing={1}>
                    {consensus.layers?.map((layer: any, index: number) => (
                      <Grid item xs={12} key={index}>
                        <Box sx={{ 
                          p: 1.5, 
                          bgcolor: layer.status === 'PASSED' ? 'success.main' : 'error.main',
                          color: 'white',
                          borderRadius: 1,
                          opacity: 0.9
                        }}>
                          <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center' }}>
                            <Typography variant="body2" sx={{ fontWeight: 600 }}>
                              Layer {layer.layer_number}: {layer.name}
                            </Typography>
                            <Typography variant="body2" sx={{ fontWeight: 700 }}>
                              {(layer.confidence * 100).toFixed(0)}%
                            </Typography>
                          </Box>
                        </Box>
                      </Grid>
                    ))}
                  </Grid>
                </Box>
              )}
            </CardContent>
          </Card>
        </Grid>
      </Grid>

      {/* Positions Table */}
      <Grid container spacing={3}>
        <Grid item xs={12}>
          <Card>
            <CardContent>
              <Typography variant="h6" sx={{ fontWeight: 600, mb: 2 }}>
                Active Positions ({positions.length})
              </Typography>
              {loading ? (
                <Box>
                  <Skeleton variant="rectangular" height={60} sx={{ mb: 1 }} />
                  <Skeleton variant="rectangular" height={60} />
                </Box>
              ) : !positions || positions.length === 0 ? (
                <Typography color="text.secondary" align="center" sx={{ py: 4 }}>
                  No active positions
                </Typography>
              ) : (
                <Box>
                  {(Array.isArray(positions) ? positions : []).map((position: any) => (
                    <Card key={position.id} sx={{ mb: 1, bgcolor: 'background.default' }}>
                      <CardContent sx={{ py: 1.5 }}>
                        <Grid container spacing={2} alignItems="center">
                          <Grid item xs={2}>
                            <Typography variant="body2" sx={{ fontWeight: 700 }}>
                              {position.symbol}
                            </Typography>
                            <Chip 
                              label={position.side} 
                              size="small" 
                              color={position.side === 'SHORT' ? 'error' : 'success'}
                            />
                          </Grid>
                          <Grid item xs={2}>
                            <Typography variant="caption" color="text.secondary">Entry</Typography>
                            <Typography variant="body2">${position.entry_price?.toFixed(2)}</Typography>
                          </Grid>
                          <Grid item xs={2}>
                            <Typography variant="caption" color="text.secondary">Current</Typography>
                            <Typography variant="body2">${position.current_price?.toFixed(2)}</Typography>
                          </Grid>
                          <Grid item xs={2}>
                            <Typography variant="caption" color="text.secondary">P&L</Typography>
                            <Typography 
                              variant="body2" 
                              sx={{ 
                                fontWeight: 700, 
                                color: position.pnl >= 0 ? 'success.main' : 'error.main' 
                              }}
                            >
                              ${position.pnl?.toFixed(2)} ({position.pnl_percent?.toFixed(2)}%)
                            </Typography>
                          </Grid>
                          <Grid item xs={2}>
                            <Typography variant="caption" color="text.secondary">Consensus</Typography>
                            <Typography variant="body2">{(position.consensus * 100).toFixed(0)}%</Typography>
                          </Grid>
                          <Grid item xs={2}>
                            <Typography variant="caption" color="text.secondary">Duration</Typography>
                            <Typography variant="body2">{position.duration}</Typography>
                          </Grid>
                        </Grid>
                      </CardContent>
                    </Card>
                  ))}
                </Box>
              )}
            </CardContent>
          </Card>
        </Grid>
      </Grid>
    </Box>
  );
}

