import React from 'react';
import { Box } from '@mui/material';
import { TradingSignals } from '../components/TradingSignals';

export default function SignalsPage() {
  return (
    <Box sx={{ p: 3 }}>
      <TradingSignals />
    </Box>
  );
}

