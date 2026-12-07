import React from 'react';
import PropTypes from 'prop-types';
import { Box, makeStyles, Paper, Typography } from '@material-ui/core';
import clsx from 'clsx';
import GameMove from './GameMoves';

const useStyles = makeStyles((theme) => ({
  card: ({ enabled, spare, inverted }) => ({
    display: 'flex',
    flexDirection: inverted ? 'column-reverse' : 'column',
    flexBasis: spare ? null : '50%',
    maxWidth: spare ? '100%' : '50%',
    height: '142px',
    alignItems: 'center',
    padding: theme.spacing(1, 0),
    cursor: enabled ? 'pointer' : 'default',
    color: enabled ? theme.palette.common.white : theme.palette.action.disabled,
    backgroundColor: enabled ? theme.palette.background.paper : '#1a1d21',
    borderStyle: 'solid',
    borderWidth: '1px',
    [inverted ? 'borderBottomColor' : 'borderTopColor']: theme.palette.primary.main,
  }),
  selected: {
    borderColor: theme.palette.primary.main,
  },
  spare: {
    flexBasis: null,
    width: '156px',
    height: '142px',
  },
  noMoves: {
    borderColor: theme.palette.error.main,
  },
  hasMoves: {
    borderColor: theme.palette.grey['600'],
  },
  error: {
    color: theme.palette.error.main,
  },
  played: {
    borderColor: theme.palette.secondary.dark,
  },
}));

function GameCard({
  name,
  direction,
  setCard,
  selected,
  enabled,
  moves,
  masterMoves,
  opponentMasterMoves,
  spare,
  canMove,
  discard,
  inverted,
  showPlayed,
}) {
  const classes = useStyles({ enabled, spare, inverted });
  const options = [];
  if (masterMoves && masterMoves.length > 0) {
    options.push({ label: 'Master', moves: masterMoves });
  }
  if (moves.length > 0 && (masterMoves || opponentMasterMoves)) {
    options.push({ label: 'Student', moves });
  }
  if (opponentMasterMoves) {
    options.push({ label: 'Their Master', moves: opponentMasterMoves, opponent: true });
  }
  const handler = () => {
    if (enabled && !canMove) {
      discard(name);
    } else if (enabled) {
      setCard({ card: name, moves, masterMoves, opponentMasterMoves, direction });
    }
  };
  return (
    <Paper
      className={clsx({
        [classes.card]: true,
        [classes.spare]: spare,
        [classes.noMoves]: enabled && !canMove,
        [classes.hasMoves]: enabled && canMove && !selected,
        [classes.selected]: selected,
        [classes.played]: showPlayed,
      })}
      onClick={handler}
    >
      <Typography variant="subtitle1">{name}</Typography>
      {options.length > 1 ? (
        <Box display="flex" justifyContent="space-evenly" width="100%">
          {options.map(({ label, moves: optionMoves, opponent }) => (
            <Box display="flex" flexDirection="column" alignItems="center" key={label}>
              <GameMove
                moves={optionMoves}
                direction={direction}
                inverted={inverted}
                cellSize={options.length > 2 ? 8 : 11}
                opponent={opponent}
              />
              <Typography variant="caption">{label}</Typography>
            </Box>
          ))}
        </Box>
      ) : (
        <GameMove moves={moves} direction={direction} inverted={inverted} />
      )}
      {!canMove && enabled && (
        <Typography className={classes.error} variant="caption">
          Discard
        </Typography>
      )}
      {showPlayed && <Typography variant="caption">(played)</Typography>}
    </Paper>
  );
}
GameCard.defaultProps = {
  masterMoves: null,
  opponentMasterMoves: null,
  enabled: false,
  selected: false,
  spare: false,
  inverted: false,
  canMove: true,
  discard: () => {},
  showPlayed: false,
};
GameCard.propTypes = {
  enabled: PropTypes.bool,
  selected: PropTypes.bool,
  name: PropTypes.string.isRequired,
  direction: PropTypes.string.isRequired,
  setCard: PropTypes.func.isRequired,
  moves: PropTypes.arrayOf(
    PropTypes.shape({
      x: PropTypes.number.isRequired,
      y: PropTypes.number.isRequired,
    }),
  ).isRequired,
  masterMoves: PropTypes.arrayOf(
    PropTypes.shape({
      x: PropTypes.number.isRequired,
      y: PropTypes.number.isRequired,
    }),
  ),
  opponentMasterMoves: PropTypes.arrayOf(
    PropTypes.shape({
      x: PropTypes.number.isRequired,
      y: PropTypes.number.isRequired,
    }),
  ),
  spare: PropTypes.bool,
  canMove: PropTypes.bool,
  discard: PropTypes.func,
  inverted: PropTypes.bool,
  showPlayed: PropTypes.bool,
};

export default GameCard;
