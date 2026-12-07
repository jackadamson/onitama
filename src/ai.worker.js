const onitamaLib = import('./gameLib');

onmessage = async (e) => {
  const { agentMove } = await onitamaLib;
  const result = agentMove(e.data);
  postMessage(result);
};
