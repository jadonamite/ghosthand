import React from 'react';

/**
 * PolicyVisualizer provides a real-time view of the GHOSTHAND enforcement rules.
 * It connects to the ManifestVault contract to display current constraints.
 */
interface Props {
    manifest: any;
    currentSpend: number;
}

export const PolicyVisualizer: React.FC<Props> = ({ manifest, currentSpend }) => {
    return (
        <div className="p-6 bg-slate-900 text-white rounded-lg border border-cyan-500 shadow-lg">
            <h2 className="text-xl font-bold mb-4 text-cyan-400">Active Manifest Enforcement</h2>
            <div className="space-y-4">
                <div className="flex justify-between">
                    <span>Single Tx Cap:</span>
                    <span className="font-mono text-green-400">${manifest.maxSingle}</span>
                </div>
                <div className="flex justify-between">
                    <span>Daily Outflow:</span>
                    <span className="font-mono text-yellow-400">${currentSpend} / ${manifest.maxDaily}</span>
                </div>
                <div className="mt-4">
                    <p className="text-sm text-slate-400 mb-2">Approved Contracts:</p>
                    <ul className="text-xs font-mono space-y-1">
                        {manifest.allowedContracts.map((c: string) => (
                            <li key={c} className="bg-slate-800 p-1 rounded">{c}</li>
                        ))}
                    </ul>
                </div>
            </div>
        </div>
    );
};
