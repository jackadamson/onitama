import React from 'react';
import PropTypes from 'prop-types';
import { Link } from 'react-router-dom';
import {
  Box,
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  makeStyles,
  Typography,
} from '@material-ui/core';

const useStyles = makeStyles((theme) => ({
  dialog: {
    padding: theme.spacing(8, 8, 8, 8),
    display: 'flex',
    flexDirection: 'column',
    justifyContent: 'center',
    alignItems: 'center',
  },
  content: {
    display: 'flex',
    flexDirection: 'column',
    alignItems: 'center',
  },
}));
const titleFromStatus = {
  Waiting: 'Waiting for Opponent',
  OpponentDisconnected: 'Opponent disconnected, waiting for them to re-connect',
  Disconnected: 'Disconnected from server',
  Errored: 'Game Error',
};
function WaitingOverlay({ state: { connection, roomId, error }, reconnect }) {
  const classes = useStyles();
  const title = titleFromStatus[connection] || connection;
  const isWaiting = connection === 'Waiting';
  const isConnecting = connection === 'Connecting';
  const isOpponentDisconnected = connection === 'OpponentDisconnected';
  const isDisconnected = connection === 'Disconnected';
  const isErrored = connection === 'Errored';
  const open = isWaiting || isConnecting || isDisconnected || isOpponentDisconnected || isErrored;
  const showReconnect = isDisconnected || isErrored;
  return (
    <Dialog open={open} classes={{ paper: classes.dialog }} transitionDuration={0}>
      <DialogTitle>{title}</DialogTitle>
      <DialogContent className={classes.content}>
        {!isConnecting && !showReconnect && roomId && (
          <Box minWidth="280px">
            <Typography variant="subtitle1">Room Code</Typography>
            <Typography variant="h2" align="center" style={{ letterSpacing: '0.2em' }}>
              {roomId}
            </Typography>
            <Typography variant="body2" align="center">
              Your friend taps Join Room and enters this code.
            </Typography>
          </Box>
        )}
        {error && <Typography variant="body1">{error}</Typography>}
      </DialogContent>
      <DialogActions>
        <Button variant="contained" color="secondary" component={Link} to="/">
          Go Home
        </Button>
        {showReconnect && (
          <Button variant="contained" color="primary" onClick={reconnect}>
            Reconnect
          </Button>
        )}
      </DialogActions>
    </Dialog>
  );
}
WaitingOverlay.propTypes = {
  state: PropTypes.shape({
    connection: PropTypes.string.isRequired,
    roomId: PropTypes.string,
    error: PropTypes.string,
  }).isRequired,
  reconnect: PropTypes.func.isRequired,
};

export default WaitingOverlay;
