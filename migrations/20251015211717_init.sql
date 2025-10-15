-- Add migration script here
-- Solana Indexer Database Schema

-- Enable UUID extension for potential future use
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

-- Blocks table
CREATE TABLE IF NOT EXISTS blocks (
    slot BIGINT PRIMARY KEY,
    blockhash VARCHAR(88) NOT NULL,
    parent_slot BIGINT,
    block_time BIGINT,
    block_height BIGINT,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Transactions table
CREATE TABLE IF NOT EXISTS transactions (
    id BIGSERIAL PRIMARY KEY,
    signature VARCHAR(88) UNIQUE NOT NULL,
    slot BIGINT NOT NULL REFERENCES blocks(slot) ON DELETE CASCADE,
    fee BIGINT NOT NULL,
    sender VARCHAR(44) NOT NULL,
    receiver VARCHAR(44) NOT NULL,
    created_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP WITH TIME ZONE DEFAULT CURRENT_TIMESTAMP
);

-- Indexes for better query performance
CREATE INDEX IF NOT EXISTS idx_blocks_block_time ON blocks(block_time);
CREATE INDEX IF NOT EXISTS idx_blocks_block_height ON blocks(block_height);
CREATE INDEX IF NOT EXISTS idx_blocks_parent_slot ON blocks(parent_slot);

CREATE INDEX IF NOT EXISTS idx_transactions_slot ON transactions(slot);
CREATE INDEX IF NOT EXISTS idx_transactions_signature ON transactions(signature);
CREATE INDEX IF NOT EXISTS idx_transactions_sender ON transactions(sender);
CREATE INDEX IF NOT EXISTS idx_transactions_receiver ON transactions(receiver);
CREATE INDEX IF NOT EXISTS idx_transactions_created_at ON transactions(created_at);

-- Function to update updated_at timestamp
CREATE OR REPLACE FUNCTION update_updated_at_column()
RETURNS TRIGGER AS $$
BEGIN
    NEW.updated_at = CURRENT_TIMESTAMP;
    RETURN NEW;
END;
$$ LANGUAGE plpgsql;

-- Triggers to automatically update updated_at
CREATE TRIGGER update_blocks_updated_at
    BEFORE UPDATE ON blocks
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

CREATE TRIGGER update_transactions_updated_at
    BEFORE UPDATE ON transactions
    FOR EACH ROW
    EXECUTE FUNCTION update_updated_at_column();

-- Comments for documentation
COMMENT ON TABLE blocks IS 'Stores Solana blockchain block data';
COMMENT ON TABLE transactions IS 'Stores Solana blockchain transaction data';

COMMENT ON COLUMN blocks.slot IS 'Unique slot number for the block';
COMMENT ON COLUMN blocks.blockhash IS 'Hash of the block (base58 encoded, max 88 chars)';
COMMENT ON COLUMN blocks.parent_slot IS 'Slot number of the parent block';
COMMENT ON COLUMN blocks.block_time IS 'Unix timestamp of when the block was produced';
COMMENT ON COLUMN blocks.block_height IS 'Height of the block in the blockchain';

COMMENT ON COLUMN transactions.signature IS 'Transaction signature (base58 encoded, max 88 chars)';
COMMENT ON COLUMN transactions.slot IS 'Slot number where this transaction was included';
COMMENT ON COLUMN transactions.fee IS 'Transaction fee in lamports';
COMMENT ON COLUMN transactions.sender IS 'Public key of the sender (base58 encoded, 44 chars)';
COMMENT ON COLUMN transactions.receiver IS 'Public key of the receiver (base58 encoded, 44 chars)';
