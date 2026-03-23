export interface GhostManifest {
    manifestId: string;
    owner: string;
    agentPubkey: string;
    permissions: {
        allowedContracts: string[];
        allowedAssets: string[];
        maxSingleTxValueUsdc: number;
        maxHourlyOutflowUsdc: number;
        maxDailyOutflowUsdc: number;
    };
    vetoWindowSeconds: number;
}

export interface AgentAction {
    targetContract: string;
    functionName: string;
    args: any[];
    usdcValue: number;
}
