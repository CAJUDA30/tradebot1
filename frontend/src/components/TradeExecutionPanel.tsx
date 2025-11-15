import React, { useState } from 'react';
import {
  Card,
  CardContent,
  Typography,
  Box,
  TextField,
  Button,
  Grid,
  Select,
  MenuItem,
  FormControl,
  InputLabel,
  Chip,
  Alert,
  Slider,
  InputAdornment,
} from '@mui/material';
import {
  PlayArrow,
  TrendingUp,
  TrendingDown,
  Warning,
} from '@mui/icons-material';
import apiService from '../services/ApiService';

export const TradeExecutionPanel: React.FC = () => {
  const [symbol, setSymbol] = useState('BTCUSDT');
  const [side, setSide] = useState<'LONG' | 'SHORT'>('SHORT');
  const [amount, setAmount] = useState('100');
  const [leverage, setLeverage] = useState(20);
  const [preview, setPreview] = useState<any>(null);
  const [executing, setExecuting] = useState(false);
  const [result, setResult] = useState<any>(null);

  const popularSymbols = ['BTCUSDT', 'ETHUSDT', 'BNBUSDT', 'SOLUSDT', 'XRPUSDT'];

  const handlePreviewTrade = async () => {
    const mockPreview = {
      symbol,
      side,
      amount: parseFloat(amount),
      leverage,
      entry_price: side === 'SHORT' ? 43250.00 : 43275.00,
      position_size: (parseFloat(amount) * leverage),
      estimated_fee: parseFloat(amount) * 0.0004,
      margin_required: parseFloat(amount),
      liquidation_price: side === 'SHORT' ? 45000.00 : 41500.00,
      consensus_score: 0.89,
      risk_level: leverage > 15 ? 'HIGH' : leverage > 10 ? 'MEDIUM' : 'LOW',
    };
    setPreview(mockPreview);
  };

  const handleExecuteTrade = async () => {
    setExecuting(true);
    setResult(null);
    
    try {
      // ✅ REAL API CALL - Execute trade through backend
      const tradeParams = {
        symbol,
        side,
        amount: parseFloat(amount),
        leverage,
        entry_price: preview?.entry_price,
        stop_loss: undefined,
        take_profit: undefined,
      };
      
      console.log('⚡ Executing trade:', tradeParams);
      const response = await apiService.executeTrade(tradeParams);
      
      if (response.success) {
        setResult({
          success: true,
          message: `✅ Trade executed successfully!\nTrade ID: ${response.trade_id}\nConsensus: ${(response.consensus_score * 100).toFixed(1)}%`,
          trade_id: response.trade_id,
          consensus_score: response.consensus_score,
        });
        setPreview(null);
        
        // Reset form after 3 seconds
        setTimeout(() => {
          setResult(null);
          setAmount('100');
        }, 3000);
      } else {
        setResult({
          success: false,
          message: `❌ Trade rejected!\nReason: ${response.reason || response.message}\nConsensus: ${(response.consensus_score * 100).toFixed(1)}%`,
        });
      }
    } catch (error: any) {
      console.error('❌ Error executing trade:', error);
      setResult({
        success: false,
        message: `Trade execution failed: ${error.message || 'Unknown error'}`,
      });
    } finally {
      setExecuting(false);
    }
  };

  return (
    <Card>
      <CardContent>
        <Typography variant="h5" sx={{ fontWeight: 700, mb: 3 }}>
          ⚡ Quick Trade Execution
        </Typography>

        {result && (
          <Alert 
            severity={result.success ? 'success' : 'error'} 
            sx={{ mb: 2 }}
            onClose={() => setResult(null)}
          >
            {result.message}
            {result.trade_id && (
              <Typography variant="caption" display="block" sx={{ mt: 0.5 }}>
                Trade ID: {result.trade_id}
              </Typography>
            )}
          </Alert>
        )}

        <Grid container spacing={2}>
          {/* Symbol Selection */}
          <Grid item xs={12}>
            <Box sx={{ display: 'flex', gap: 1, flexWrap: 'wrap', mb: 2 }}>
              {popularSymbols.map((sym) => (
                <Chip
                  key={sym}
                  label={sym}
                  onClick={() => setSymbol(sym)}
                  color={symbol === sym ? 'primary' : 'default'}
                  variant={symbol === sym ? 'filled' : 'outlined'}
                />
              ))}
            </Box>
          </Grid>

          {/* Side Selection */}
          <Grid item xs={12}>
            <Box sx={{ display: 'flex', gap: 2 }}>
              <Button
                fullWidth
                variant={side === 'LONG' ? 'contained' : 'outlined'}
                color="success"
                startIcon={<TrendingUp />}
                onClick={() => setSide('LONG')}
                sx={{ py: 1.5 }}
              >
                LONG
              </Button>
              <Button
                fullWidth
                variant={side === 'SHORT' ? 'contained' : 'outlined'}
                color="error"
                startIcon={<TrendingDown />}
                onClick={() => setSide('SHORT')}
                sx={{ py: 1.5 }}
              >
                SHORT
              </Button>
            </Box>
          </Grid>

          {/* Amount */}
          <Grid item xs={12} md={6}>
            <TextField
              fullWidth
              label="Amount (USDT)"
              value={amount}
              onChange={(e) => setAmount(e.target.value)}
              type="number"
              InputProps={{
                startAdornment: <InputAdornment position="start">$</InputAdornment>,
              }}
            />
          </Grid>

          {/* Leverage Slider */}
          <Grid item xs={12} md={6}>
            <Typography variant="caption" color="text.secondary">
              Leverage: {leverage}x
            </Typography>
            <Slider
              value={leverage}
              onChange={(_, value) => setLeverage(value as number)}
              min={1}
              max={50}
              step={1}
              marks={[
                { value: 1, label: '1x' },
                { value: 10, label: '10x' },
                { value: 20, label: '20x' },
                { value: 50, label: '50x' },
              ]}
              valueLabelDisplay="auto"
            />
          </Grid>

          {/* Preview Trade */}
          <Grid item xs={12}>
            <Button
              fullWidth
              variant="outlined"
              onClick={handlePreviewTrade}
              sx={{ mb: 2 }}
            >
              Preview Trade
            </Button>
          </Grid>

          {/* Preview Details */}
          {preview && (
            <>
              <Grid item xs={12}>
                <Box sx={{ 
                  p: 2, 
                  bgcolor: preview.risk_level === 'HIGH' ? 'error.dark' : 'info.dark', 
                  borderRadius: 2 
                }}>
                  <Grid container spacing={2}>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Entry Price</Typography>
                      <Typography variant="h6" sx={{ fontWeight: 700 }}>
                        ${preview.entry_price.toLocaleString()}
                      </Typography>
                    </Grid>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Position Size</Typography>
                      <Typography variant="h6" sx={{ fontWeight: 700 }}>
                        ${preview.position_size.toLocaleString()}
                      </Typography>
                    </Grid>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Margin Required</Typography>
                      <Typography variant="body2">${preview.margin_required}</Typography>
                    </Grid>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Est. Fee</Typography>
                      <Typography variant="body2">${preview.estimated_fee.toFixed(2)}</Typography>
                    </Grid>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Liquidation Price</Typography>
                      <Typography variant="body2" color="error.main">
                        ${preview.liquidation_price.toLocaleString()}
                      </Typography>
                    </Grid>
                    <Grid item xs={6}>
                      <Typography variant="caption" color="text.secondary">Consensus</Typography>
                      <Typography variant="body2" color="success.main">
                        {(preview.consensus_score * 100).toFixed(0)}%
                      </Typography>
                    </Grid>
                  </Grid>

                  {preview.risk_level === 'HIGH' && (
                    <Alert severity="warning" sx={{ mt: 2 }} icon={<Warning />}>
                      High Risk: Using {leverage}x leverage. Liquidation risk is elevated.
                    </Alert>
                  )}
                </Box>
              </Grid>

              {/* Execute Button */}
              <Grid item xs={12}>
                <Button
                  fullWidth
                  variant="contained"
                  color={side === 'SHORT' ? 'error' : 'success'}
                  size="large"
                  startIcon={<PlayArrow />}
                  onClick={handleExecuteTrade}
                  disabled={executing || preview.consensus_score < 0.85}
                  sx={{ py: 1.5, fontWeight: 700 }}
                >
                  {executing ? 'Executing...' : `Execute ${side} Trade`}
                </Button>
                {preview.consensus_score < 0.85 && (
                  <Typography variant="caption" color="error" display="block" sx={{ mt: 1, textAlign: 'center' }}>
                    Consensus too low for execution (minimum 85%)
                  </Typography>
                )}
              </Grid>
            </>
          )}
        </Grid>
      </CardContent>
    </Card>
  );
};

