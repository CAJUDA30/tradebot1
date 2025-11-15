import React from 'react';
import { Box, Grid } from '@mui/material';
import { WalletDisplay } from '../components/WalletDisplay';
import { TradeExecutionPanel } from '../components/TradeExecutionPanel';

export default function WalletPage() {
  return (
    <Box sx={{ p: 3 }}>
      <Grid container spacing={3}>
        <Grid item xs={12} lg={8}>
          <WalletDisplay />
        </Grid>
        <Grid item xs={12} lg={4}>
          <TradeExecutionPanel />
        </Grid>
      </Grid>
    </Box>
  );
}

