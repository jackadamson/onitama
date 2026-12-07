import React from 'react';
import PropTypes from 'prop-types';
import {
  Box,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  Typography,
} from '@material-ui/core';

function RoomCodeDialog({ code, open, onClose }) {
  return (
    <Dialog open={open} onClose={onClose}>
      <DialogTitle>Room Code</DialogTitle>
      <DialogContent>
        <Box display="flex" flexDirection="column" alignItems="center" minWidth="240px">
          <Typography variant="h2" style={{ letterSpacing: '0.2em' }}>
            {code}
          </Typography>
          <Box m={1} />
          <Typography variant="body2" align="center">
            Your friend taps Join Room on the home screen and enters this code.
          </Typography>
        </Box>
      </DialogContent>
      <DialogActions>
        <Button variant="contained" color="primary" onClick={onClose}>
          Close
        </Button>
      </DialogActions>
    </Dialog>
  );
}

RoomCodeDialog.propTypes = {
  code: PropTypes.string.isRequired,
  open: PropTypes.bool.isRequired,
  onClose: PropTypes.func.isRequired,
};

export default RoomCodeDialog;
