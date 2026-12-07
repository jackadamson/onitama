import React, { useCallback, useState } from 'react';
import { useSnackbar } from 'notistack';
import useLocalGame from './hooks/useLocalGame';
import Loading from './Loading';
import GameBoard from './GameBoard';

const getMoves = (src, card, turn, grid) => {
  if (!src || !card) {
    return () => false;
  }
  const tile = grid[src.y][src.x];
  const controllingOpponent = !tile.startsWith(turn);
  const isMaster = tile.endsWith('King');
  let { moves } = card;
  if (controllingOpponent) {
    moves = card.opponentMasterMoves || [];
  } else if (isMaster && card.masterMoves) {
    moves = card.masterMoves;
  }
  const strMoves =
    turn === 'Red'
      ? moves.map(({ x, y }) => `${src.x + x},${src.y + y}`)
      : moves.map(({ x, y }) => `${src.x - x},${src.y - y}`);
  const dstSet = new Set(strMoves);
  return (x, y) => dstSet.has(`${x},${y}`);
};

function LocalGame() {
  const { enqueueSnackbar } = useSnackbar();
  const { state, playMove, reset } = useLocalGame();
  const [card, setCard] = useState(null);
  const [src, setSrc] = useState(null);
  const move = useCallback(
    (dst) => {
      if (!card || !src) {
        return;
      }
      if (!playMove) {
        enqueueSnackbar('Game loading, try again', { variant: 'warning' });
        return;
      }
      const action = { card: card.card, src, dst, type: 'Move' };
      const error = playMove(action);
      if (error) {
        enqueueSnackbar(error, { variant: 'error' });
      } else {
        setCard(null);
        setSrc(null);
      }
    },
    [playMove, src, card, enqueueSnackbar],
  );
  const discard = useCallback(
    (discardCard) => {
      if (!playMove) {
        enqueueSnackbar('Game loading, try again', { variant: 'warning' });
        return;
      }
      const action = { card: discardCard, type: 'Discard' };
      const error = playMove(action);
      if (error) {
        enqueueSnackbar(error, { variant: 'error' });
      } else {
        setCard(null);
        setSrc(null);
      }
    },
    [playMove, enqueueSnackbar],
  );
  if (!state) {
    return <Loading />;
  }
  const { blueCards, redCards, spare, turn, grid, canMove, winner } = state;
  const isMoveValid = getMoves(src, card, turn, grid);
  return (
    <GameBoard
      src={src}
      setSrc={setSrc}
      card={card}
      setCard={setCard}
      blueCards={blueCards}
      redCards={redCards}
      grid={grid}
      isMoveValid={isMoveValid}
      canMove={canMove}
      reset={reset}
      winner={winner}
      spare={spare}
      turn={turn}
      move={move}
      discard={discard}
    />
  );
}

export default LocalGame;
