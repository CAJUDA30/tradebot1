import React from 'react';
import { Box } from '@mui/material';
import { VerificationLogs } from '../components/VerificationLogs';

export default function VerificationPage() {
  return (
    <Box sx={{ p: 3 }}>
      <VerificationLogs />
    </Box>
  );
}

