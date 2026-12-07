import React, { useCallback, useState } from 'react';
import { Box, Button, TextField, Typography } from '@material-ui/core';
import { Link, useHistory } from 'react-router-dom';
import useStyles from './menuStyles';
import GithubRibbon from './GithubRibbon';
import { useAppUpdater } from './updateManager';

function Home() {
  const classes = useStyles();
  const history = useHistory();
  const [code, setCode] = useState('');
  const joinWithCode = useCallback(() => {
    if (code.length === 4) {
      history.push(`/r/${code}`);
    }
  }, [code, history]);
  useAppUpdater();
  return (
    <Box className={classes.outer}>
      <GithubRibbon />
      <Typography variant="h2">Onitama App</Typography>
      <Box m={1} />
      <Button
        component={Link}
        to="/help"
        variant="contained"
        color="secondary"
        className={classes.button}
      >
        How to Play
      </Button>
      <Box m={1} />
      <Button
        component={Link}
        to="/ai"
        variant="contained"
        color="primary"
        className={classes.button}
      >
        Single Player
      </Button>
      <Box m={1} />
      <Button
        component={Link}
        to="/l/"
        variant="contained"
        color="primary"
        className={classes.button}
      >
        Local Multiplayer
      </Button>
      <Button
        component={Link}
        to="/r/"
        variant="contained"
        color="primary"
        className={classes.button}
      >
        Online Multiplayer
      </Button>
      <Box m={1} />
      <Box display="flex" flexDirection="row" alignItems="center">
        <TextField
          value={code}
          onChange={(e) => setCode(e.target.value.replace(/\D/g, '').slice(0, 4))}
          onKeyPress={(e) => e.key === 'Enter' && joinWithCode()}
          placeholder="Room code"
          variant="outlined"
          size="small"
          inputProps={{ inputMode: 'numeric', pattern: '[0-9]*', maxLength: 4 }}
          style={{ width: 130 }}
        />
        <Box m={0.5} />
        <Button
          variant="contained"
          color="primary"
          disabled={code.length !== 4}
          onClick={joinWithCode}
        >
          Join
        </Button>
      </Box>

      {process.env.REACT_APP_LOCAL_AI && (
        <>
          <Box m={1} />
          <Button
            component={Link}
            to="/t"
            variant="contained"
            color="primary"
            className={classes.button}
          >
            Training Mode
          </Button>
        </>
      )}
      <Box m={1} />
      <Button
        component={Link}
        to="/settings"
        variant="contained"
        color="secondary"
        className={classes.button}
      >
        Settings (NEW)
      </Button>
    </Box>
  );
}

export default Home;
