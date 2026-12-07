import React, { useCallback, useState } from 'react';
import PropTypes from 'prop-types';
import { useHistory } from 'react-router-dom';
import {
  Button,
  Dialog,
  DialogActions,
  DialogContent,
  DialogTitle,
  TextField,
} from '@material-ui/core';

function JoinRoomDialog({ open, onClose }) {
  const history = useHistory();
  const [code, setCode] = useState('');
  const complete = code.length === 4;
  const join = useCallback(() => {
    if (complete) {
      history.push(`/r/${code}`);
      onClose();
    }
  }, [complete, code, history, onClose]);
  return (
    <Dialog open={open} onClose={onClose}>
      <DialogTitle>Join Room</DialogTitle>
      <DialogContent>
        <TextField
          id="room-code-input"
          autoFocus
          value={code}
          onChange={(e) => setCode(e.target.value.replace(/\D/g, '').slice(0, 4))}
          onKeyPress={(e) => e.key === 'Enter' && join()}
          label="4-digit room code"
          variant="outlined"
          inputProps={{ inputMode: 'numeric', pattern: '[0-9]*', maxLength: 4 }}
        />
      </DialogContent>
      <DialogActions>
        <Button onClick={onClose}>Cancel</Button>
        <Button variant="contained" color="primary" disabled={!complete} onClick={join}>
          Join
        </Button>
      </DialogActions>
    </Dialog>
  );
}

JoinRoomDialog.propTypes = {
  open: PropTypes.bool.isRequired,
  onClose: PropTypes.func.isRequired,
};

export default JoinRoomDialog;
