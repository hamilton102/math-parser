#include <stdio.h>
#include <stdlib.h>
#include <ctype.h>
#include <string.h>
#include <math.h>

typedef enum {
    TOK_NUM,
    TOK_PLUS,
    TOK_MINUS,
    TOK_MULT,
    TOK_DIV,
    TOK_LPAREN,
    TOK_RPAREN,
    // final project part
    TOK_POW,
    TOK_FACT,
    TOK_ROOT,
    TOK_LOG,
    TOK_END
} token_type;

typedef struct {
    token_type type;
    // we can always downcast the double to an int if it's not a double
    double value;
} token;

typedef enum {
    // a node is either a number or an operation
    NODE_NUM,
    NODE_OP
} NodeType;

typedef struct AST {
    NodeType type;

    // numbers
    double value;
    // operations
    token_type op;
    // new graph nodes
    struct AST* left;
    struct AST* right;
} AST;

// global token / position
token* tokens;
int pos = 0;

token* tokenize(char* input) {
    token* toks = malloc(sizeof(token) * 1024);
    int i = 0, t = 0;

    while (input[i] != '\0' && input[i] != '\n') {
        if (isspace(input[i])) {
            i++;
            continue;
        }

        if (isdigit(input[i])) {
            double val = 0;
            while (isdigit(input[i])) {
                val = val * 10 + (input[i] - '0');
                i++;
            }
            toks[t++] = (token){TOK_NUM, val};
            continue;
        }

        switch (input[i]) {
            case '+': toks[t++] = (token){TOK_PLUS, 0}; break;
            case '-': toks[t++] = (token){TOK_MINUS, 0}; break;
            case '*': toks[t++] = (token){TOK_MULT, 0}; break;
            case '/': toks[t++] = (token){TOK_DIV, 0}; break;
            case '(': toks[t++] = (token){TOK_LPAREN, 0}; break;
            case ')': toks[t++] = (token){TOK_RPAREN, 0}; break;
            default:
                printf("Unknown character: %c\n", input[i]);
                exit(1);
        }
        i++;
    }

    toks[t++] = (token){TOK_END, 0};
    return toks;
}

AST* make_num(double value) {
    AST* node = malloc(sizeof(AST));
    node->type = NODE_NUM;
    node->value = value;
    node->left = node->right = NULL;
    return node;
}

AST* make_binop(token_type op, AST* left, AST* right) {
    AST* node = malloc(sizeof(AST));
    node->type = NODE_OP;
    node->op = op;
    node->left = left;
    node->right = right;
    return node;
}

token current_token() {
    return tokens[pos];
}

void eat(token_type type) {
    if (current_token().type == type) {
        pos++;
    } else {
        printf("Unexpected token\n");
        exit(1);
    }
}

AST* parse_expr();

AST* parse_factor() {
    token tok = current_token();

    if (tok.type == TOK_NUM) {
        eat(TOK_NUM);
        return make_num(tok.value);
    }

    if (tok.type == TOK_LPAREN) {
        eat(TOK_LPAREN);
        AST* node = parse_expr();
        eat(TOK_RPAREN);
        return node;
    }

    // else unkown factor
    printf("Invalid factor\n");
    exit(1);
}

AST* parse_term() {
    AST* node = parse_factor();

    while (current_token().type == TOK_MULT ||
           current_token().type == TOK_DIV) {

        token tok = current_token();
        if (tok.type == TOK_MULT) {
            eat(TOK_MULT);
            node = make_binop(TOK_MULT, node, parse_factor());
        } else if (tok.type == TOK_DIV) {
            eat(TOK_DIV);
            node = make_binop(TOK_DIV, node, parse_factor());
        }
    }

    return node;
}

AST* parse_expr() {
    AST* node = parse_term();

    while (current_token().type == TOK_PLUS ||
           current_token().type == TOK_MINUS) {

        token tok = current_token();
        if (tok.type == TOK_PLUS) {
            eat(TOK_PLUS);
            node = make_binop(TOK_PLUS, node, parse_term());
        } else if (tok.type == TOK_MINUS) {
            eat(TOK_MINUS);
            node = make_binop(TOK_MINUS, node, parse_term());
        }
    }

    return node;
}

// debug helper function
void print_ast(AST* node) {
    if (!node) return;

    if (node->type == NODE_NUM) {
        printf("%d", node->value);
    } else {
        printf("(");
        print_ast(node->left);

        switch (node->op) {
            case TOK_PLUS: printf(" + "); break;
            case TOK_MINUS: printf(" - "); break;
            case TOK_MULT: printf(" * "); break;
            case TOK_DIV: printf(" / "); break;
            default: break;
        }

        print_ast(node->right);
        printf(")");
    }
}

double eval(AST* node) {
    if (!node) {
        printf("Node error\n");
        exit(1);
    }

    if (node->type == NODE_NUM) {
        return node->value;
    }

    double left = eval(node->left);
    double right = eval(node->right);

    switch (node->op) {
        case TOK_PLUS:  return left + right;
        case TOK_MINUS: return left - right;
        case TOK_MULT:  return left * right;
        case TOK_DIV:
            if (right == 0) {
                printf("Error: division by zero\n");
                exit(1);
            }
            return left / right;
        case TOK_ROOT: return sqrt(right);
        default:
            printf("Unknown operator\n");
            exit(1);
    }
}

int main() {
    char input[1024];

    while (fgets(input, sizeof(input), stdin)) {
        tokens = tokenize(input);
        pos = 0;

        AST* tree = parse_expr();
        int result = eval(tree);
        printf("= %d\n", result);
    }

    return 0;
}
