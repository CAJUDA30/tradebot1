import React, { useState, useEffect } from 'react';
import {
  Card,
  CardContent,
  Typography,
  Box,
  Chip,
  Button,
  Grid,
  IconButton,
  LinearProgress,
  Tooltip,
} from '@mui/material';
import {
  TrendingUp,
  TrendingDown,
  Refresh,
  CheckCircle,
  Cancel,
  PlayArrow,
} from '@mui/icons-material';
import apiService from '../services/ApiService';

interface TradingSignal {
  id: string;
  symbol: string;
  signal_type: 'LONG' | 'SHORT' | 'HOLD';
  confidence: number;
  entry_price: number;
  target_price: number;
  stop_loss: number;
  expected_profit: number;
  risk_reward: number;
  consensus_score: number;
  timestamp: string;
  reasons: string[];
}

export const TradingSignals: React.FC = () => {
  const [signals, setSignals] = useState<TradingSignal[]>([]);
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    loadSignals();
    const interval = setInterval(loadSignals, 5000); // Update every 5 seconds
    
    return () => clearInterval(interval);
  }, []);

  const loadSignals = async () => {
    try {
      // ✅ REAL API CALL - No more mock data!
      const signalsData = await apiService.getSignals();
      
      // Map API response to component format
      const formattedSignals: TradingSignal[] = signalsData.map((s: any) => ({
        id: s.id,
        symbol: s.symbol,
        signal_type: s.action as 'LONG' | 'SHORT',
        confidence: s.confidence,
        entry_price: s.entry_price,
        target_price: s.target_price,
        stop_loss: s.stop_loss,
        expected_profit: Math.abs(s.target_price - s.entry_price),
        risk_reward: s.risk_reward,
        consensus_score: s.consensus,
        timestamp: s.timestamp,
        reasons: s.reasoning || [],
      }));
      
      setSignals(formattedSignals);
      setLoading(false);
      console.log('✅ Signals loaded from real API:', formattedSignals);
    } catch (error) {
      console.error('❌ Error loading signals:', error);
      setLoading(false);
    }
  };

  const handleExecuteSignal = async (signalId: string, symbol: string) => {
    try {
      console.log(`⚡ Executing signal ${signalId} for ${symbol}`);
      const result = await apiService.executeSignal(signalId);
      
      if (result.success) {
        alert(`✅ Signal executed!\nTrade ID: ${result.trade_id}\nConsensus: ${(result.consensus_score * 100).toFixed(1)}%`);
        loadSignals(); // Refresh signals
      } else {
        alert(`❌ Signal execution failed!\nReason: ${result.reason || result.message}`);
      }
    } catch (error: any) {
      console.error('❌ Error executing signal:', error);
      alert(`Failed to execute signal: ${error.message || 'Unknown error'}`);
    }
  };

  return (
    <Card>
      <CardContent>
        <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'center', mb: 3 }}>
          <Typography variant="h5" sx={{ fontWeight: 700 }}>
            🎯 AI Trading Signals
          </Typography>
          <IconButton onClick={loadSignals}>
            <Refresh />
          </IconButton>
        </Box>

        {loading ? (
          <LinearProgress />
        ) : (
          <Grid container spacing={2}>
            {signals.map((signal) => (
              <Grid item xs={12} key={signal.id}>
                <Card 
                  variant="outlined" 
                  sx={{ 
                    borderLeft: `4px solid ${signal.signal_type === 'SHORT' ? '#f44336' : '#4caf50'}`,
                    bgcolor: 'background.default',
                  }}
                >
                  <CardContent>
                    <Box sx={{ display: 'flex', justifyContent: 'space-between', alignItems: 'flex-start', mb: 2 }}>
                      <Box>
                        <Box sx={{ display: 'flex', alignItems: 'center', gap: 1, mb: 1 }}>
                          <Typography variant="h6" sx={{ fontWeight: 700 }}>
                            {signal.symbol}
                          </Typography>
                          <Chip 
                            label={signal.signal_type}
                            color={signal.signal_type === 'SHORT' ? 'error' : 'success'}
                            size="small"
                            sx={{ fontWeight: 700 }}
                            icon={signal.signal_type === 'SHORT' ? <TrendingDown /> : <TrendingUp />}
                          />
                          <Chip 
                            label={`${(signal.confidence * 100).toFixed(0)}% Confidence`}
                            size="small"
                            variant="outlined"
                          />
                        </Box>
                        <Typography variant="caption" color="text.secondary">
                          Generated {new Date(signal.timestamp).toLocaleTimeString()}
                        </Typography>
                      </Box>
                      <Button
                        variant="contained"
                        color="primary"
                        startIcon={<PlayArrow />}
                        onClick={() => handleExecuteSignal(signal.id, signal.symbol)}
                        size="small"
                      >
                        Execute
                      </Button>
                    </Box>

                    <Grid container spacing={2} sx={{ mb: 2 }}>
                      <Grid item xs={3}>
                        <Typography variant="caption" color="text.secondary">Entry</Typography>
                        <Typography variant="body2" sx={{ fontWeight: 700 }}>
                          ${signal.entry_price.toLocaleString()}
                        </Typography>
                      </Grid>
                      <Grid item xs={3}>
                        <Typography variant="caption" color="text.secondary">Target</Typography>
                        <Typography variant="body2" sx={{ fontWeight: 700, color: 'success.main' }}>
                          ${signal.target_price.toLocaleString()}
                        </Typography>
                      </Grid>
                      <Grid item xs={3}>
                        <Typography variant="caption" color="text.secondary">Stop Loss</Typography>
                        <Typography variant="body2" sx={{ fontWeight: 700, color: 'error.main' }}>
                          ${signal.stop_loss.toLocaleString()}
                        </Typography>
                      </Grid>
                      <Grid item xs={3}>
                        <Typography variant="caption" color="text.secondary">R:R Ratio</Typography>
                        <Typography variant="body2" sx={{ fontWeight: 700 }}>
                          {signal.risk_reward.toFixed(1)}:1
                        </Typography>
                      </Grid>
                    </Grid>

                    <Box sx={{ mb: 2 }}>
                      <Box sx={{ display: 'flex', justifyContent: 'space-between', mb: 0.5 }}>
                        <Typography variant="caption">8-Layer Consensus</Typography>
                        <Typography variant="caption" sx={{ fontWeight: 700 }}>
                          {(signal.consensus_score * 100).toFixed(0)}%
                        </Typography>
                      </Box>
                      <LinearProgress 
                        variant="determinate" 
                        value={signal.consensus_score * 100} 
                        color={signal.consensus_score > 0.85 ? 'success' : 'warning'}
                        sx={{ height: 6, borderRadius: 1 }}
                      />
                    </Box>

                    <Box>
                      <Typography variant="caption" color="text.secondary" sx={{ fontWeight: 600 }}>
                        Signal Reasons:
                      </Typography>
                      <Box sx={{ mt: 1 }}>
                        {signal.reasons.map((reason, index) => (
                          <Box key={index} sx={{ display: 'flex', alignItems: 'center', gap: 1, mb: 0.5 }}>
                            <CheckCircle sx={{ fontSize: 16, color: 'success.main' }} />
                            <Typography variant="caption">{reason}</Typography>
                          </Box>
                        ))}
                      </Box>
                    </Box>

                    <Box sx={{ mt: 2, p: 1, bgcolor: 'success.dark', borderRadius: 1 }}>
                      <Typography variant="caption" sx={{ fontWeight: 700, color: 'success.contrastText' }}>
                        Expected Profit: ${signal.expected_profit.toFixed(2)} per unit
                      </Typography>
                    </Box>
                  </CardContent>
                </Card>
              </Grid>
            ))}
          </Grid>
        )}
      </CardContent>
    </Card>
  );
};

