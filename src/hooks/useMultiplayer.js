import { useState, useEffect, useCallback } from 'react';
import { useSnackbar } from 'notistack';
import { useHistory } from 'react-router';
import { WEBSOCKET_BASE } from '../config';
import { MultiplayerGame } from '../onitamalib';
import logger from '../logger';
import onEvent from '../events';
import getMeta from '../meta';
import { useAppUpdater } from '../updateManager';

const getClientToken = () => {
  const bytes = new Uint8Array(16);
  window.crypto.getRandomValues(bytes);
  const fresh = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  try {
    const stored = window.localStorage.getItem('onitama-client');
    if (stored && /^[0-9a-f]{32}$/.test(stored)) {
      return stored;
    }
    window.localStorage.setItem('onitama-client', fresh);
  } catch (e) {
    // storage unavailable, token lasts for this page load only
  }
  return fresh;
};

const PROBE_TIMEOUT_MS = 3000;

const useMultiplayer = (roomId, isAi) => {
  const checkUpdate = useAppUpdater();
  const [state, setState] = useState(null);
  const [handlers, setHandlers] = useState({});
  const { enqueueSnackbar } = useSnackbar();
  // Toggle this to force a reconnect
  const [reconnectVal, setReconnectVal] = useState(false);
  const history = useHistory();
  const reconnect = useCallback(() => {
    setReconnectVal((current) => !current);
  }, [setReconnectVal, state?.roomId, history]);
  useEffect(() => {
    let mounted = true;
    const setStateMounted = (val) => {
      if (mounted) setState(val);
    };
    const onError = (err) => {
      enqueueSnackbar(err, { variant: 'error', persist: false });
      checkUpdate();
    };
    const roomPath = `${isAi ? 'ai/' : ''}${roomId || ''}`;
    const roomUrl = `${WEBSOCKET_BASE}${roomPath}?client=${getClientToken()}`;
    const sock = new WebSocket(roomUrl);
    let lastMessageAt = Date.now();
    const keepAlive = setInterval(() => {
      if (sock.readyState === WebSocket.OPEN) {
        sock.send('ping');
      }
    }, 30000);
    let probe = null;
    const onVisibilityChange = () => {
      if (document.visibilityState !== 'visible' || !roomId || isAi) {
        return;
      }
      if (sock.readyState !== WebSocket.OPEN) {
        setReconnectVal((current) => !current);
        return;
      }
      const probeStartedAt = Date.now();
      sock.send('ping');
      clearTimeout(probe);
      probe = setTimeout(() => {
        if (lastMessageAt < probeStartedAt) {
          setReconnectVal((current) => !current);
        }
      }, PROBE_TIMEOUT_MS);
    };
    document.addEventListener('visibilitychange', onVisibilityChange);
    sock.binaryType = 'arraybuffer';
    const onSend = (data) => {
      sock.send(data);
    };
    const game = new MultiplayerGame(getMeta(), setStateMounted, onError, onSend, onEvent);
    const onMessage = (e) => {
      lastMessageAt = Date.now();
      if (typeof e.data === 'string') {
        logger.log('Received string', e.data);
      } else {
        game.handleMsg(e);
      }
    };
    setHandlers({
      playMove: (m) => game.move(m),
      reset: () => game.reset(),
    });
    const onClose = () => {
      logger.log('Disconnected');
      setStateMounted((current) => ({ ...current, connection: 'Disconnected' }));
    };
    sock.addEventListener('close', onClose);
    sock.addEventListener('message', onMessage);
    return () => {
      clearInterval(keepAlive);
      clearTimeout(probe);
      document.removeEventListener('visibilitychange', onVisibilityChange);
      mounted = false;
      sock.close(1000);
    };
  }, [enqueueSnackbar, roomId, history, reconnectVal, isAi]);
  const stateRoomId = state?.roomId;
  useEffect(() => {
    if (stateRoomId && !roomId) {
      history.replace(`/r/${stateRoomId}`);
    }
  }, [history, roomId, stateRoomId, checkUpdate]);
  logger.log(state);
  return { state, reconnect, ...handlers };
};

export default useMultiplayer;
